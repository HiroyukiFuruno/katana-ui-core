from __future__ import annotations
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
from .context import RELEASE_PREFLIGHT, REPO, SCRIPT


class DirectCleanupAcquiresGuardOnFixtureMethods:
    def test_direct_cleanup_acquires_guard_on_fixture(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text(
                "[package]\nname = 'fixture'\nversion = '0.1.0'\nedition = '2021'\n",
            )
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn fixture() {}\n")
            subprocess.run(["git", "init", "--quiet", str(root)], check=True)
            target = root / "target" / "debug"
            target.mkdir(parents=True)
            (root / "target" / "CACHEDIR.TAG").write_text(
                "Signature: 8a477f597d28d172789f06886806bc55\n",
            )
            marker = target / "must-remain"
            marker.write_text("fixture\n")
            (root / "scripts/coverage").mkdir(parents=True)
            (root / "scripts/maintenance").mkdir(parents=True)
            fixture_script = root / "scripts/coverage/prepare-ci-storage.sh"
            shutil.copy2(SCRIPT, fixture_script)
            for name in ("cargo_guard.py", "target_lease.py"):
                shutil.copy2(REPO / "scripts/maintenance" / name, root / "scripts/maintenance" / name)
            result = subprocess.run(
                ["bash", str(fixture_script), str(root)],
                cwd=root,
                env={
                    key: value
                    for key, value in os.environ.items()
                    if not key.startswith("KUC_COVERAGE_")
                    and key not in ("GITHUB_WORKSPACE", "CARGO_TARGET_DIR")
                } | {"KUC_COVERAGE_EPHEMERAL_CLEANUP": "1"},
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse(marker.exists())

    def test_direct_cleanup_refuses_fixture_while_guard_is_held(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text(
                "[package]\nname = 'fixture'\nversion = '0.1.0'\nedition = '2021'\n",
            )
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn fixture() {}\n")
            subprocess.run(["git", "init", "--quiet", str(root)], check=True)
            target = root / "target" / "debug"
            target.mkdir(parents=True)
            (root / "target" / "CACHEDIR.TAG").write_text(
                "Signature: 8a477f597d28d172789f06886806bc55\n",
            )
            marker = target / "must-remain"
            marker.write_text("fixture\n")
            (root / "scripts/coverage").mkdir(parents=True)
            (root / "scripts/maintenance").mkdir(parents=True)
            fixture_script = root / "scripts/coverage/prepare-ci-storage.sh"
            shutil.copy2(SCRIPT, fixture_script)
            for name in ("cargo_guard.py", "target_lease.py"):
                shutil.copy2(REPO / "scripts/maintenance" / name, root / "scripts/maintenance" / name)
            holder = subprocess.Popen(
                [
                    "python3",
                    str(root / "scripts/maintenance/cargo_guard.py"),
                    "run",
                    "--",
                    "bash",
                    "-c",
                    "sleep 3",
                    "--target-dir",
                    str(root / "target"),
                ],
                cwd=REPO,
                env={
                    key: value
                    for key, value in os.environ.items()
                    if not key.startswith("KUC_COVERAGE_")
                    and key not in ("GITHUB_WORKSPACE", "CARGO_TARGET_DIR")
                },
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            try:
                time.sleep(0.2)
                result = subprocess.run(
                    ["bash", str(fixture_script), str(root)],
                    cwd=root,
                    env={
                        key: value
                        for key, value in os.environ.items()
                        if not key.startswith("KUC_COVERAGE_")
                        and key not in ("GITHUB_WORKSPACE", "CARGO_TARGET_DIR")
                    } | {"KUC_COVERAGE_EPHEMERAL_CLEANUP": "1"},
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(result.returncode, 75, result.stderr)
                self.assertTrue(marker.is_file())
            finally:
                holder.terminate()
                holder.communicate(timeout=5)

    def test_custom_target_is_rejected(self) -> None:
        result = self.run_guard(
            KUC_COVERAGE_EPHEMERAL_CLEANUP="1", GITHUB_ACTIONS="true",
            KUC_COVERAGE_GUARDED="1",
            RUNNER_ENVIRONMENT="github-hosted", RUNNER_OS="Linux",
            CARGO_TARGET_DIR="/tmp/unrelated-build",
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("default target directory", result.stderr)

    def test_other_workspace_is_rejected(self) -> None:
        result = self.run_guard(
            KUC_COVERAGE_EPHEMERAL_CLEANUP="1", GITHUB_ACTIONS="true",
            KUC_COVERAGE_GUARDED="1",
            RUNNER_ENVIRONMENT="github-hosted", RUNNER_OS="Linux",
            GITHUB_WORKSPACE="/tmp/unrelated-repository",
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("current workspace", result.stderr)

    def test_release_preflight_keeps_failed_coverage_logs(self) -> None:
        source = RELEASE_PREFLIGHT.read_text(encoding="utf-8")
        self.assertIn('COVERAGE_TEST_THREADS: "2"', source)
        self.assertIn(
            "KUC_COVERAGE_LOG_DIR: ${{ runner.temp }}/kuc-coverage-test-logs",
            source,
        )
        self.assertIn("- name: Upload failed coverage test logs", source)
        self.assertIn("if: failure() && steps.release_check.outcome == 'failure'", source)
        self.assertIn(
            "path: ${{ runner.temp }}/kuc-coverage-test-logs",
            source,
        )
