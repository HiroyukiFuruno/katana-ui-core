from __future__ import annotations

import importlib.util
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile
import unittest
from unittest.mock import patch


REPO = Path(__file__).resolve().parents[1]
SCRIPT = REPO / "scripts/coverage/prepare-ci-storage.sh"
CONTAINER_ENTRYPOINT = REPO / "scripts/coverage/run-in-container.sh"
RELEASE_PREFLIGHT = REPO / ".github/workflows/release-preflight.yml"
STRICT_COVERAGE = REPO / "scripts/run-strict-coverage.sh"
ADMISSION_PATH = REPO / "scripts/release/assert-full-gate-admission.py"
ADMISSION_SPEC = importlib.util.spec_from_file_location("assert_full_gate_admission", ADMISSION_PATH)
assert ADMISSION_SPEC and ADMISSION_SPEC.loader
ADMISSION = importlib.util.module_from_spec(ADMISSION_SPEC)
ADMISSION_SPEC.loader.exec_module(ADMISSION)


class CoverageCiStorageTests(unittest.TestCase):
    def test_native_coverage_uses_the_admitted_build_job_count(self) -> None:
        source = STRICT_COVERAGE.read_text()
        assignment = 'export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"'
        self.assertLess(source.index(assignment), source.index("resource_admission.py"))
        self.assertIn('--jobs "${CARGO_BUILD_JOBS}"', source)
        for requested, expected in ((None, "2"), ("8", "8")):
            environment = dict(os.environ)
            environment.pop("CARGO_BUILD_JOBS", None)
            if requested is not None:
                environment["CARGO_BUILD_JOBS"] = requested
            result = subprocess.run(
                ["bash", "-c", assignment + "; printenv CARGO_BUILD_JOBS"],
                env=environment, text=True, capture_output=True, check=True,
            )
            self.assertEqual(result.stdout.strip(), expected)

    def test_full_gate_admission_binds_scoped_checkout_to_pr_head(self) -> None:
        source_sha = "a" * 40
        synthetic_merge_sha = "b" * 40
        with tempfile.TemporaryDirectory() as directory:
            event = Path(directory) / "event.json"
            event.write_text(json.dumps({"repository": {"full_name": "owner/repository"}, "pull_request": {
                "number": 182, "draft": False, "head": {"ref": "release/v0.7.2", "sha": source_sha},
            }}), encoding="utf-8")
            environment = {
                "GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "pull_request",
                "GITHUB_EVENT_PATH": str(event), "GITHUB_SHA": synthetic_merge_sha,
            }
            with patch.dict(ADMISSION.os.environ, environment, clear=True), patch.object(
                ADMISSION.subprocess, "check_output", return_value=f"{source_sha}\n"
            ), patch.object(
                ADMISSION.subprocess, "run", return_value=subprocess.CompletedProcess([], 0)
            ) as run:
                self.assertEqual(ADMISSION.main(["--metadata-scope"]), 0)
        command = run.call_args.args[0]
        child_environment = run.call_args.kwargs["env"]
        self.assertEqual(command[command.index("--repository") + 1], "owner/repository")
        self.assertEqual(command[command.index("--pr-number") + 1], "182")
        self.assertEqual(command[command.index("--expected-pr-head") + 1], source_sha)
        self.assertIn("--metadata-scope", command)
        self.assertEqual(child_environment["GITHUB_SHA"], source_sha)

    def test_full_gate_admission_preserves_synthetic_merge_checkout_sha(self) -> None:
        source_sha = "a" * 40
        synthetic_merge_sha = "b" * 40
        environment = {"GITHUB_ACTIONS": "true", "GITHUB_SHA": synthetic_merge_sha}

        self.assertEqual(
            ADMISSION.verification_environment(source_sha, synthetic_merge_sha, environment),
            environment,
        )

    def test_wrapper_environment_rebinds_github_sha_for_child_verification_process(self) -> None:
        source_sha = "a" * 40
        synthetic_merge_sha = "b" * 40
        verification_module = str(REPO / "scripts" / "release")
        code = (
            "from verification_state import checkout_matches; "
            "import os; "
            f"print(checkout_matches('{source_sha}', '{source_sha}', os.environ))"
        )
        base_environment = {
            **os.environ,
            "GITHUB_ACTIONS": "true",
            "GITHUB_SHA": synthetic_merge_sha,
            "PYTHONPATH": verification_module,
        }

        original = subprocess.run(
            ["python3", "-c", code],
            env=base_environment,
            capture_output=True,
            text=True,
            check=True,
        )
        child_environment = ADMISSION.verification_environment(
            source_sha, source_sha, base_environment,
        )
        rebound = subprocess.run(
            ["python3", "-c", code],
            env=child_environment,
            capture_output=True,
            text=True,
            check=True,
        )

        self.assertEqual(original.stdout.strip(), "False")
        self.assertEqual(rebound.stdout.strip(), "True")

    def test_full_gate_admission_rejects_checkout_unrelated_to_pr_identity(self) -> None:
        with self.assertRaisesRegex(ValueError, "does not match"):
            ADMISSION.verification_environment("a" * 40, "c" * 40, {"GITHUB_SHA": "b" * 40})

    def test_host_debug_storage_budget_does_not_change_container_coverage_profile(self) -> None:
        for workflow in (RELEASE_PREFLIGHT, REPO / ".github/workflows/release.yml"):
            source = workflow.read_text()
            self.assertIn("CARGO_PROFILE_DEV_DEBUG: line-tables-only", source)
            self.assertIn("CARGO_PROFILE_TEST_DEBUG: line-tables-only", source)
        container = (REPO / "scripts/coverage/run-container.sh").read_text()
        self.assertNotIn("--env CARGO_PROFILE_DEV_DEBUG", container)
        self.assertNotIn("--env CARGO_PROFILE_TEST_DEBUG", container)
        self.assertIn("export CARGO_PROFILE_TEST_OPT_LEVEL=0", STRICT_COVERAGE.read_text())
        self.assertIn(
            '{{CARGO_GUARD}} clean -- bash scripts/coverage/prepare-ci-storage.sh',
            (REPO / "Justfile").read_text(),
        )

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

            environment = dict(os.environ)
            for name in ("CARGO_TARGET_DIR", "GITHUB_WORKSPACE", "RUNNER_OS", "RUNNER_ENVIRONMENT", "GITHUB_ACTIONS"):
                environment.pop(name, None)
            environment.update(
                KUC_COVERAGE_EPHEMERAL_CLEANUP="1",
                GITHUB_ACTIONS="true",
                RUNNER_ENVIRONMENT="github-hosted",
                RUNNER_OS="Linux",
                GITHUB_WORKSPACE=str(fixture),
            )
            result = subprocess.run(
                ["bash", str(SCRIPT), str(fixture)], cwd=fixture,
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
        for name in (
            "KUC_COVERAGE_EPHEMERAL_CLEANUP", "GITHUB_ACTIONS",
            "RUNNER_ENVIRONMENT", "RUNNER_OS", "GITHUB_WORKSPACE", "CARGO_TARGET_DIR",
        ):
            environment.pop(name, None)
        environment.update(settings)
        return subprocess.run(
            ["bash", str(SCRIPT), str(REPO)], cwd=REPO, env=environment,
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

    def test_local_cleanup_is_rejected(self) -> None:
        result = self.run_guard(KUC_COVERAGE_EPHEMERAL_CLEANUP="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("GitHub-hosted Linux", result.stderr)

    def test_custom_target_is_rejected(self) -> None:
        result = self.run_guard(
            KUC_COVERAGE_EPHEMERAL_CLEANUP="1", GITHUB_ACTIONS="true",
            RUNNER_ENVIRONMENT="github-hosted", RUNNER_OS="Linux",
            CARGO_TARGET_DIR="/tmp/unrelated-build",
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("default target directory", result.stderr)

    def test_other_workspace_is_rejected(self) -> None:
        result = self.run_guard(
            KUC_COVERAGE_EPHEMERAL_CLEANUP="1", GITHUB_ACTIONS="true",
            RUNNER_ENVIRONMENT="github-hosted", RUNNER_OS="Linux",
            GITHUB_WORKSPACE="/tmp/unrelated-repository",
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("current GitHub workspace", result.stderr)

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

    def test_failure_artifact_keeps_coverage_reports_and_storage_state(self) -> None:
        source = CONTAINER_ENTRYPOINT.read_text(encoding="utf-8")
        self.assertIn("kuc-workspace-coverage-summary.json", source)
        self.assertIn("kuc-workspace-coverage.lcov", source)
        self.assertIn("kuc-workspace-coverage-profile-v3.sha256.strict-state", source)
        self.assertIn("failure-metadata.txt", source)

    def test_report_failures_write_phase_specific_diagnostics(self) -> None:
        source = STRICT_COVERAGE.read_text(encoding="utf-8")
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

    def test_report_failure_keeps_exit_status_and_metadata(self) -> None:
        source = STRICT_COVERAGE.read_text(encoding="utf-8")
        helper_start = source.index("record_coverage_report_failure() {")
        helper_end = source.index("\ninvalidate_coverage_profile()", helper_start)
        helpers = source[helper_start:helper_end]
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_root = Path(temporary_directory)
            storage_dir = temporary_root / "storage"
            target_dir = storage_dir / "llvm-cov-target"
            diagnostics_dir = temporary_root / "diagnostics"
            target_dir.mkdir(parents=True)
            diagnostics_dir.mkdir()
            shell_test = temporary_root / "report-failure.sh"
            shell_test.write_text(
                "set -euo pipefail\n"
                f"coverage_storage_dir={shlex.quote(str(storage_dir))}\n"
                f"coverage_target_dir={shlex.quote(str(target_dir))}\n"
                f"coverage_diagnostics_dir={shlex.quote(str(diagnostics_dir))}\n"
                'coverage_report_path="${coverage_storage_dir}/kuc-workspace-coverage-summary.json"\n'
                'coverage_lcov_path="${coverage_storage_dir}/kuc-workspace-coverage.lcov"\n'
                'coverage_profile_path="${coverage_storage_dir}/kuc-workspace-coverage-profile-v3.sha256"\n'
                'coverage_strict_state_path="${coverage_profile_path}.strict-state"\n'
                f"{helpers}\n"
                "run_cargo() {\n"
                '  printf "%s\\n" "forced report failure" >&2\n'
                "  return 73\n"
                "}\n"
                "set +e\n"
                'run_coverage_report "summary-json" -p katana-ui-core\n'
                "status=$?\n"
                "set -e\n"
                '[[ "${status}" -eq 73 ]]\n'
                'grep -Fx "phase=summary-json" "${coverage_diagnostics_dir}/coverage-report-summary-json-failure.txt"\n'
                'grep -Fx "exit_status=73" "${coverage_diagnostics_dir}/coverage-report-summary-json-failure.txt"\n'
                'grep -F "forced report failure" "${coverage_diagnostics_dir}/coverage-report-summary-json.log"\n',
                encoding="utf-8",
            )
            result = subprocess.run(
                ["bash", str(shell_test)],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
