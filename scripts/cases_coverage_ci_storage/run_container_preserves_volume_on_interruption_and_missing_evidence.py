from __future__ import annotations
import json
import os
import sys
import types
from pathlib import Path
from coverage_source import strict_source
import shutil
import subprocess
import tempfile
from unittest.mock import patch
from concurrent.futures import ThreadPoolExecutor
from .context import REPO, SCRIPT, STRICT_COVERAGE, VOLUMES


class RunContainerPreservesVolumeOnInterruptionAndMissingEvidenceMethods:
    def test_run_container_preserves_volume_on_interruption_and_missing_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "scripts/coverage").mkdir(parents=True)
            for name in ("run-container.sh", "volumes.py", "image-runtime-id.py"):
                target = root / "scripts/coverage" / name
                target.write_text((REPO / "scripts/coverage" / name).read_text())
            fake_bin = root / "bin"
            fake_bin.mkdir()
            docker = fake_bin / "docker"
            layer = "sha256:" + "1" * 64
            inspect = json.dumps([{"Architecture": "arm64", "Os": "linux", "RootFS": {"Type": "layers", "Layers": [layer]}, "Config": {"Cmd": ["bash"]}}])
            docker.write_text("#!/bin/sh\n" + f"case \"$1 $2\" in\n  'image inspect') printf '%s' '{inspect}' ;;\n  'volume rm') exit 0 ;;\n  'volume ls') printf '%s\\n' \"${{KUC_TEST_VOLUME}}\" ;;\n  'system df') printf '%s' '[]' ;;\n  'ps -a') : ;;\n  'run --rm')\n    for argument in \"$@\"; do\n      if [ \"$argument\" = 'KUC_COVERAGE_REPORT_MIN_FREE_GIB' ]; then\n        printf 'report_min_free_gib=%s\\n' \"${{KUC_COVERAGE_REPORT_MIN_FREE_GIB}}\" >> \"${{KUC_TEST_DOCKER_CALLS}}\"\n      fi\n    done\n    exit \"${{KUC_TEST_RUN_STATUS:-137}}\" ;;\n  *) : ;;\nesac\n")
            docker.chmod(0o755)
            evidence = root / "evidence"
            inherited_environment = {
                **os.environ,
                # just check が host target を引き継いでも、clean 経路は disposable volume を検証する。
                "KUC_COVERAGE_HOST_TARGET_DIR": str(root / "inherited-host-target"),
                "KUC_COVERAGE_GUARDED": "1",
                "KUC_COVERAGE_REUSE": "1",
            }
            env = {
                key: value
                for key, value in inherited_environment.items()
                if not key.startswith("KUC_COVERAGE_")
            }
            env.update(
                PATH=f"{fake_bin}:{os.environ['PATH']}",
                KUC_TEST_VOLUME="kuc-coverage-target-test",
                KUC_TEST_DOCKER_CALLS=str(root / "docker-calls"),
                KUC_COVERAGE_LOG_DIR=str(evidence),
                KUC_COVERAGE_MIN_FREE_GIB="1",
                KUC_COVERAGE_REPORT_MIN_FREE_GIB="9",
            )
            result = subprocess.run(["bash", str(root / "scripts/coverage/run-container.sh"), "fixture", str(root), "1", "1", "0"], cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 137, result.stderr)
            self.assertIn("report_min_free_gib=9", (root / "docker-calls").read_text())
            env["KUC_TEST_RUN_STATUS"] = "0"
            missing = subprocess.run(["bash", str(root / "scripts/coverage/run-container.sh"), "fixture", str(root), "1", "1", "0"], cwd=root, env=env, capture_output=True, text=True)
            self.assertEqual(missing.returncode, 75, missing.stderr)
            usage = root / "tmp/maintenance/coverage-volume-usage.json"
            ledger = json.loads(usage.read_text())
            preserved = [name for name, state in ledger.items() if state.get("state") == "preserved"]
            self.assertEqual(len(preserved), 2, ledger)
            self.assertTrue(all(name.startswith("kuc-coverage-target-") for name in preserved), ledger)
            evidence_volume = (evidence / "volume-preserved.txt").read_text().split("volume=", 1)[1].splitlines()[0]
            self.assertIn(evidence_volume, preserved, ledger)
            self.assertNotEqual(evidence_volume, env["KUC_TEST_VOLUME"])
            self.assertTrue((evidence / ".kuc-preserve-target").is_file())
            self.assertTrue((evidence / "volume-preserved.txt").is_file())

    def test_usage_ledger_concurrent_updates_do_not_drop_preserved_state(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text("{}")
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock):
                def update(index: int) -> None:
                    with VOLUMES.usage_update() as state:
                        state[f"volume-{index}"] = {"state": "preserved" if index == 0 else "active"}
                with ThreadPoolExecutor(max_workers=8) as pool:
                    list(pool.map(update, range(8)))
            state = json.loads(usage.read_text())
            self.assertEqual(len(state), 8)
            self.assertEqual(state["volume-0"]["state"], "preserved")

    def test_windows_usage_lock_uses_msvcrt_exclusive_lock(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text("{}")
            calls: list[tuple[int, int, int]] = []
            fake_msvcrt = types.SimpleNamespace(
                LK_LOCK=1,
                LK_UNLCK=2,
                locking=lambda fd, mode, size: calls.append((fd, mode, size)),
            )
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES.os, "name", "nt"), patch.dict(sys.modules, {"msvcrt": fake_msvcrt}):
                with VOLUMES.usage_update() as state:
                    state["windows"] = {"state": "active"}
            self.assertEqual([mode for _, mode, _ in calls], [1, 2])
            self.assertIn("windows", json.loads(usage.read_text()))

    def test_local_guarded_cleanup_runs_without_github_workspace(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "Cargo.toml").write_text("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\n")
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn fixture() {}\n")
            subprocess.run(["git", "init", "--quiet", str(root)], check=True)
            target = root / "target" / "debug"
            target.mkdir(parents=True)
            (root / "target" / "CACHEDIR.TAG").write_text("Signature: 8a477f597d28d172789f06886806bc55\n")
            (target / "stale").write_text("stale")
            (root / "scripts/coverage").mkdir(parents=True)
            (root / "scripts/maintenance").mkdir(parents=True)
            fixture_script = root / "scripts/coverage/prepare-ci-storage.sh"
            shutil.copy2(SCRIPT, fixture_script)
            for name in ("cargo_guard.py", "target_lease.py"):
                shutil.copy2(REPO / "scripts/maintenance" / name, root / "scripts/maintenance" / name)
            fixture_env = {
                key: value
                for key, value in os.environ.items()
                if not key.startswith("KUC_COVERAGE_")
                and key not in ("GITHUB_WORKSPACE", "CARGO_TARGET_DIR")
            }
            fixture_env["KUC_COVERAGE_EPHEMERAL_CLEANUP"] = "1"
            result = subprocess.run(["bash", str(fixture_script), str(root.resolve())], cwd=root, env=fixture_env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse(target.exists())

    def test_report_failures_write_phase_specific_diagnostics(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        self.assertIn(
            'coverage_diagnostics_dir="${KUC_COVERAGE_LOG_DIR:-${coverage_target_dir}/kuc-coverage-diagnostics}"',
            source,
        )
        self.assertIn("record_coverage_report_failure()", source)
        self.assertIn("run_coverage_report()", source)
        self.assertIn('run_coverage_report "summary-json"', source)
        self.assertIn('run_coverage_report "lcov"', source)
        self.assertIn("phase=%s", source)
        self.assertIn("exit_status=%s", source)
        self.assertIn("target_profraw_count=%s", source)
        self.assertIn('df -Pk "${coverage_storage_dir}"', source)
