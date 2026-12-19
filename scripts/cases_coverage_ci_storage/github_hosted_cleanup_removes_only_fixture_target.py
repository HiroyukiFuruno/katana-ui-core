from __future__ import annotations
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from .context import RELEASE_PREFLIGHT, REPO, SCRIPT


class GithubHostedCleanupRemovesOnlyFixtureTargetMethods:
    def test_github_hosted_cleanup_removes_only_fixture_target(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            fixture = (Path(directory) / "fixture-repository").resolve()
            source = fixture / "src"
            evidence = fixture / "evidence"
            source.mkdir(parents=True)
            evidence.mkdir()
            (fixture / "Cargo.toml").write_text(
                "[package]\nname = \"cleanup-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
                encoding="utf-8",
            )
            (source / "lib.rs").write_text("pub fn fixture() {}\n", encoding="utf-8")
            (evidence / "release-check.txt").write_text("keep this evidence\n", encoding="utf-8")
            (fixture / "outside-target.txt").write_text("keep this source-adjacent file\n", encoding="utf-8")
            subprocess.run(
                ["git", "init", "--quiet", str(fixture)], check=True,
                capture_output=True, text=True,
            )
            subprocess.run(
                ["cargo", "build", "--offline", "--manifest-path", str(fixture / "Cargo.toml")],
                check=True,
                capture_output=True,
                text=True,
                env={key: value for key, value in os.environ.items() if key != "CARGO_TARGET_DIR"},
            )
            target = fixture / "target" / "debug" / "build" / "egui"
            target.mkdir(parents=True)
            (target / "libegui.rlib").write_bytes(b"stale build artifact")
            (fixture / "scripts/coverage").mkdir(parents=True)
            (fixture / "scripts/maintenance").mkdir(parents=True)
            fixture_script = fixture / "scripts/coverage/prepare-ci-storage.sh"
            shutil.copy2(SCRIPT, fixture_script)
            for name in ("cargo_guard.py", "target_lease.py"):
                shutil.copy2(REPO / "scripts/maintenance" / name, fixture / "scripts/maintenance" / name)

            environment = dict(os.environ)
            for name in tuple(environment):
                if name.startswith("KUC_COVERAGE_"):
                    environment.pop(name, None)
            for name in ("CARGO_TARGET_DIR", "GITHUB_WORKSPACE", "RUNNER_OS", "RUNNER_ENVIRONMENT", "GITHUB_ACTIONS"):
                environment.pop(name, None)
            environment.update(
                KUC_COVERAGE_EPHEMERAL_CLEANUP="1",
                KUC_COVERAGE_GUARDED="1",
                GITHUB_ACTIONS="true",
                RUNNER_ENVIRONMENT="github-hosted",
                RUNNER_OS="Linux",
                GITHUB_WORKSPACE=str(fixture),
            )
            result = subprocess.run(
                ["bash", str(fixture_script), str(fixture)], cwd=fixture,
                env=environment, capture_output=True, text=True, check=False,
            )

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse((fixture / "target").exists(), result.stdout)
            self.assertTrue((fixture / "Cargo.toml").is_file())
            self.assertTrue((source / "lib.rs").is_file())
            self.assertEqual((evidence / "release-check.txt").read_text(encoding="utf-8"), "keep this evidence\n")
            self.assertEqual((fixture / "outside-target.txt").read_text(encoding="utf-8"), "keep this source-adjacent file\n")

    def test_full_gate_admission_preserves_failure_until_ready_and_rechecks_updates(self) -> None:
        script = REPO / "scripts/release/assert-full-gate-admission.py"
        cases = [(True, 1), (False, 1), ("false", 1), (None, 1)]
        with tempfile.TemporaryDirectory() as directory:
            event = Path(directory) / "event.json"
            for draft, expected in cases:
                event.write_text(json.dumps({"pull_request": {
                    "draft": draft, "head": {"ref": "release/v0.7.0"},
                }}))
                result = subprocess.run(
                    ["python3", str(script)], capture_output=True, text=True,
                    env={**os.environ, "GITHUB_EVENT_NAME": "pull_request", "GITHUB_EVENT_PATH": str(event)},
                )
                with self.subTest(draft=draft):
                    self.assertEqual(result.returncode, expected, result.stderr)
        source = RELEASE_PREFLIGHT.read_text()
        self.assertIn("types: [opened, synchronize, reopened, ready_for_review]", source)
        self.assertLess(source.index("run: python3 scripts/release/assert-full-gate-admission.py"), source.index("- name: Install Rust"))
        self.assertNotIn("if:", source[source.index("- name: Admit final candidate"):source.index("- name: Install Rust")])

    def test_manual_and_non_release_admission_keep_existing_gate_and_invalid_events_fail(self) -> None:
        script = REPO / "scripts/release/assert-full-gate-admission.py"
        with tempfile.TemporaryDirectory() as directory:
            event = Path(directory) / "event.json"
            event.write_text(json.dumps({"pull_request": {
                "draft": True, "head": {"ref": "feature/example"},
            }}))
            for name, expected in [("workflow_dispatch", 0), ("pull_request", 0), ("push", 1)]:
                result = subprocess.run(
                    ["python3", str(script)], capture_output=True, text=True,
                    env={**os.environ, "GITHUB_EVENT_NAME": name, "GITHUB_EVENT_PATH": str(event)},
                )
                with self.subTest(event=name):
                    self.assertEqual(result.returncode, expected, result.stderr)

    def run_guard(self, **settings: str) -> subprocess.CompletedProcess[str]:
        environment = dict(os.environ)
        for name in tuple(environment):
            if name.startswith("KUC_COVERAGE_"):
                # just check の host target / guarded 状態を実 target へ持ち込まない。
                environment.pop(name, None)
        for name in (
            "GITHUB_ACTIONS", "RUNNER_ENVIRONMENT", "RUNNER_OS",
            "GITHUB_WORKSPACE", "CARGO_TARGET_DIR",
        ):
            environment.pop(name, None)
        environment.update(settings)
        environment.setdefault("KUC_COVERAGE_EPHEMERAL_CLEANUP", "0")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            (root / "Cargo.toml").write_text(
                "[package]\nname = 'fixture'\nversion = '0.1.0'\nedition = '2021'\n",
            )
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub fn fixture() {}\n")
            subprocess.run(["git", "init", "--quiet", str(root)], check=True)
            return subprocess.run(
                ["bash", str(SCRIPT), str(root)], cwd=root, env=environment,
                capture_output=True, text=True, check=False,
            )

    def test_default_does_not_clean(self) -> None:
        result = self.run_guard()
        self.assertEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        self.assertEqual(result.stderr, "")

    def test_invalid_flag_is_rejected(self) -> None:
        result = self.run_guard(KUC_COVERAGE_EPHEMERAL_CLEANUP="invalid")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("must be 0 or 1", result.stderr)
