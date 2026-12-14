from __future__ import annotations

import importlib.util
import json
import os
import sys
import types
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch
from concurrent.futures import ThreadPoolExecutor


REPO = Path(__file__).resolve().parents[1]
SCRIPT = REPO / "scripts/coverage/prepare-ci-storage.sh"
CONTAINER_ENTRYPOINT = REPO / "scripts/coverage/run-in-container.sh"
RELEASE_PREFLIGHT = REPO / ".github/workflows/release-preflight.yml"
STRICT_COVERAGE = REPO / "scripts/run-strict-coverage.sh"
VOLUMES_PATH = REPO / "scripts/coverage/volumes.py"
VOLUMES_SPEC = importlib.util.spec_from_file_location("coverage_volumes", VOLUMES_PATH)
assert VOLUMES_SPEC and VOLUMES_SPEC.loader
VOLUMES = importlib.util.module_from_spec(VOLUMES_SPEC)
VOLUMES_SPEC.loader.exec_module(VOLUMES)
RUNNER_STORAGE = REPO / "scripts/ci/reclaim-coverage-runner-storage.sh"
ANDROID_RECLAIM = REPO / "scripts/ci/reclaim-github-runner-android-sdk.py"
ANDROID_SPEC = importlib.util.spec_from_file_location("reclaim_android_sdk", ANDROID_RECLAIM)
assert ANDROID_SPEC and ANDROID_SPEC.loader
ANDROID = importlib.util.module_from_spec(ANDROID_SPEC)
ANDROID_SPEC.loader.exec_module(ANDROID)
ADMISSION_PATH = REPO / "scripts/release/assert-full-gate-admission.py"
ADMISSION_SPEC = importlib.util.spec_from_file_location("assert_full_gate_admission", ADMISSION_PATH)
assert ADMISSION_SPEC and ADMISSION_SPEC.loader
ADMISSION = importlib.util.module_from_spec(ADMISSION_SPEC)
ADMISSION_SPEC.loader.exec_module(ADMISSION)


class CoverageCiStorageTests(unittest.TestCase):
    def test_runner_storage_reclamation_only_prunes_regenerable_caches(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_bin = root / "bin"
            fake_bin.mkdir()
            calls = root / "calls"
            docker = fake_bin / "docker"
            docker.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$*\" >> {shlex.quote(str(calls))}\n")
            docker.chmod(0o755)
            df = fake_bin / "df"
            df.write_text("#!/bin/sh\necho 'Filesystem 1024-blocks Used Available Capacity Mounted'\necho '/dev 200000000 100000000 100000000 50% /'\n")
            df.chmod(0o755)
            fake_python = fake_bin / "python3"
            fake_python.write_text(f"#!/bin/sh\nprintf 'python3 %s\\n' \"$*\" >> {shlex.quote(str(calls))}\n")
            fake_python.chmod(0o755)
            sudo = fake_bin / "sudo"
            sudo.write_text(
                f"#!/bin/sh\n"
                f"if [ \"$1\" = -n ]; then exit 0; fi\n"
                f"printf 'sudo %s\\n' \"$*\" >> {shlex.quote(str(calls))}\n",
            )
            sudo.chmod(0o755)
            environment = dict(os.environ)
            environment.update({
                "PATH": f"{fake_bin}:{environment['PATH']}",
                "GITHUB_ACTIONS": "true",
                "RUNNER_ENVIRONMENT": "github-hosted",
                "RUNNER_OS": "Linux",
            })
            result = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            recorded = calls.read_text()
            self.assertIn("reclaim-github-runner-android-sdk.py", recorded)
            self.assertIn("builder prune --all --force", recorded)
            self.assertIn("sudo apt-get clean", recorded)
            self.assertIn("reclaimed_kib=", result.stdout)
            self.assertIn("host_floor_gib=80", result.stdout)
            self.assertIn("container_floor_gib=80", result.stdout)
            self.assertIn("phase_headroom_gib=8", result.stdout)
            environment["KUC_COVERAGE_MIN_FREE_GIB"] = "95"
            insufficient = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(insufficient.returncode, 75)
            environment["KUC_COVERAGE_MIN_FREE_GIB"] = "80"
            environment["KUC_COVERAGE_HOST_MIN_FREE_GIB"] = "95"
            host_floor_insufficient = subprocess.run(
                ["bash", str(RUNNER_STORAGE), str(root)],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(host_floor_insufficient.returncode, 75)

    def test_runner_storage_reclamation_is_not_a_local_cleanup_entrypoint(self) -> None:
        result = subprocess.run(
            ["bash", str(RUNNER_STORAGE), str(REPO / ".codex")],
            env={**os.environ, "GITHUB_ACTIONS": "false"},
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("GitHub-hosted CI", result.stderr)

    def test_runner_storage_reclamation_precedes_strict_coverage(self) -> None:
        workflow = RELEASE_PREFLIGHT.read_text(encoding="utf-8")
        reclaim = workflow.index("reclaim-coverage-runner-storage.sh")
        strict = workflow.index("- name: Strict coverage check")
        self.assertLess(reclaim, strict)

    def test_android_sdk_fixture_is_reclaimed_only_when_workflow_does_not_use_android(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sdk = root / "android-sdk"
            (sdk / "platforms").mkdir(parents=True)
            (sdk / "platforms" / "placeholder.bin").write_bytes(b"regenerable")
            def remove_fixture(command, **_kwargs):
                shutil.rmtree(sdk)
                return subprocess.CompletedProcess(command, 0, "", "")

            with patch.dict(os.environ, {"RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_OS": "Linux"}):
                result = ANDROID.reclaim(root, sdk, run_command=remove_fixture)
            self.assertEqual(result, 0)
            self.assertFalse(sdk.exists())

    def test_android_sdk_fixture_is_preserved_when_workflow_references_android(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            sdk = root / "android-sdk"
            sdk.mkdir()
            (sdk / "keep.bin").write_bytes(b"keep")
            workflows = root / ".github" / "workflows"
            workflows.mkdir(parents=True)
            (workflows / "release-preflight.yml").write_text(
                "jobs:\n  strict-coverage:\n    env:\n      ANDROID_HOME: /usr/local/lib/android\n  other:\n    run: true\n",
            )
            with patch.dict(os.environ, {"RUNNER_ENVIRONMENT": "github-hosted", "RUNNER_OS": "Linux"}):
                result = ANDROID.reclaim(root, sdk, run_command=subprocess.run)
            self.assertEqual(result, 75)
            self.assertTrue((sdk / "keep.bin").exists())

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
            'KUC_COVERAGE_EPHEMERAL_CLEANUP=1 bash scripts/coverage/prepare-ci-storage.sh',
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

    def test_failure_artifact_keeps_coverage_reports_and_storage_state(self) -> None:
        source = CONTAINER_ENTRYPOINT.read_text(encoding="utf-8")
        self.assertIn("kuc-workspace-coverage-summary.json", source)
        self.assertIn("kuc-workspace-coverage.lcov", source)
        self.assertIn("kuc-workspace-coverage-profile-v3.sha256.strict-state", source)
        self.assertIn("failure-metadata.txt", source)

    def test_container_preserves_owned_target_when_evidence_or_run_is_incomplete(self) -> None:
        wrapper = (REPO / "scripts/coverage/run-container.sh").read_text(encoding="utf-8")
        self.assertIn('preserve_target=0', wrapper)
        self.assertIn('"${exit_status}" -ne 0', wrapper)
        self.assertIn(".kuc-preserve-target", wrapper)
        self.assertIn('"${preserve_target}" == "0"', wrapper)
        self.assertIn("volume-preserved.txt", wrapper)

        entrypoint = CONTAINER_ENTRYPOINT.read_text(encoding="utf-8")
        self.assertIn("copy_failed=0", entrypoint)
        self.assertIn('"${coverage_log_dir}/.kuc-preserve-target"', entrypoint)
        self.assertIn("copy_failed", entrypoint)

    def test_capacity_floor_is_checked_before_each_coverage_phase(self) -> None:
        source = STRICT_COVERAGE.read_text(encoding="utf-8")
        self.assertIn("check_coverage_capacity()", source)
        self.assertIn("check_coverage_capacity instrumented-build", source)
        self.assertIn(
            'coverage_report_min_free_gib="${KUC_COVERAGE_REPORT_MIN_FREE_GIB:-4}"',
            source,
        )
        self.assertIn(
            'check_coverage_capacity summary-report "${coverage_report_min_free_gib}"',
            source,
        )
        self.assertIn(
            'check_coverage_capacity lcov-report "${coverage_report_min_free_gib}"',
            source,
        )
        self.assertIn("coverage_report_min_free_gib < 4", source)
        self.assertIn("KUC_COVERAGE_REPORT_MIN_FREE_GIB", source)
        self.assertIn("KUC_COVERAGE_MIN_FREE_GIB", source)
        self.assertIn("return 75", source)

    def test_strict_coverage_capacity_function_keeps_build_floor_and_report_reserve(self) -> None:
        source = STRICT_COVERAGE.read_text(encoding="utf-8")
        function_start = source.index("check_coverage_capacity() {")
        function_end = source.index("\n}\n", function_start) + 3
        function = source[function_start:function_end]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            fake_bin = root / "bin"
            fake_bin.mkdir()
            (fake_bin / "df").write_text(
                "#!/bin/sh\n"
                "printf '%s\\n' 'Filesystem 1024-blocks Used Available Capacity Mounted'\n"
                "printf '%s\\n' '/dev 100000000 92000000 8000000 92% /'\n"
            )
            (fake_bin / "df").chmod(0o755)
            fixture = root / "capacity.sh"
            fixture.write_text(
                "#!/usr/bin/env bash\nset -u\n"
                "coverage_storage_dir=\"$1\"\n"
                "coverage_min_free_gib=80\n"
                f"{function}\n"
                "set +e\n"
                "check_coverage_capacity instrumented-build\n"
                "build_status=$?\n"
                "check_coverage_capacity summary-report 4\n"
                "report_status=$?\n"
                "check_coverage_capacity lcov-report 8\n"
                "headroom_status=$?\n"
                "printf '%s %s %s\\n' \"$build_status\" \"$report_status\" \"$headroom_status\"\n"
            )
            fixture.chmod(0o755)
            result = subprocess.run(
                [str(fixture), str(root)],
                env={**os.environ, "PATH": f"{fake_bin}:{os.environ['PATH']}"},
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip().splitlines()[-1], "75 0 75")

    def test_strict_coverage_report_reserve_rejects_invalid_values(self) -> None:
        source = STRICT_COVERAGE.read_text(encoding="utf-8")
        start = source.index('coverage_report_min_free_gib="${KUC_COVERAGE_REPORT_MIN_FREE_GIB:-4}"')
        end = source.index("\nfi\n", start) + 4
        validation = source[start:end]
        result = subprocess.run(
            ["bash", "-c", f"set -u\n{validation}"],
            env={**os.environ, "KUC_COVERAGE_REPORT_MIN_FREE_GIB": "3"},
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(result.returncode, 1)
        self.assertIn("at least 4 GiB", result.stderr)

    def test_preserved_volume_is_durable_until_explicit_reclaim(self) -> None:
        source = (REPO / "scripts/coverage/volumes.py").read_text(encoding="utf-8")
        self.assertIn('state.get("state") == "preserved"', source)
        self.assertIn('"reclaim-preserved"', source)
        self.assertIn('"mark-preserved"', source)
        self.assertIn("allow_preserved=True", source)
        wrapper = (REPO / "scripts/coverage/run-container.sh").read_text(encoding="utf-8")
        self.assertIn("mark-preserved", wrapper)
        self.assertIn("forget", wrapper)

    def test_local_guarded_cleanup_does_not_require_github_workspace(self) -> None:
        source = SCRIPT.read_text(encoding="utf-8")
        self.assertIn('python3 "${coverage_guard}" clean -- cargo clean', source)
        self.assertIn(' -n "${GITHUB_WORKSPACE:-}" ', source)

    def test_preserved_volume_is_not_removed_and_reclaim_is_explicit(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text(json.dumps({"kuc-coverage-target-x": {"state": "preserved"}}))
            calls: list[tuple[str, ...]] = []
            def fake_docker(*args: str) -> str:
                calls.append(args)
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-x\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("ps", "-a"):
                    return ""
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
                self.assertNotIn(("volume", "rm", "kuc-coverage-target-x"), calls)
                self.assertEqual(VOLUMES.remove_unused(("kuc-coverage-target-x",), allow_preserved=True), ["kuc-coverage-target-x"])

    def test_shared_registry_and_unknown_dynamic_target_are_not_auto_removed(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text("{}")
            removed: list[str] = []
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-cargo-registry\nkuc-coverage-target-unknown\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("volume", "rm"):
                    removed.append(args[2])
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
            self.assertEqual(removed, [])

    def test_active_owner_is_protected_during_mark_and_container_start_race(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            from datetime import datetime, timezone
            usage.write_text(json.dumps({"kuc-coverage-target-race": {"state": "active", "observed_at": datetime.now(timezone.utc).isoformat()}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-race\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])

    def test_stale_active_orphan_can_be_reclaimed_after_owner_grace(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            from datetime import datetime, timedelta, timezone
            old = (datetime.now(timezone.utc) - timedelta(hours=7)).isoformat()
            usage.write_text(json.dumps({"kuc-coverage-target-orphan": {"state": "active", "observed_at": old}}))
            removed: list[str] = []
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-orphan\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                if args[:2] == ("ps", "-a"):
                    return ""
                if args[:2] == ("volume", "rm"):
                    removed.append(args[2])
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])
                self.assertEqual(VOLUMES.remove_unused(("kuc-coverage-target-orphan",), allow_active=True), ["kuc-coverage-target-orphan"])
            self.assertEqual(removed, ["kuc-coverage-target-orphan"])

    def test_active_owner_pid_and_start_token_protect_running_volume(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            pid = os.getpid()
            token = VOLUMES.process_start_token(pid)
            usage.write_text(json.dumps({"kuc-coverage-target-live": {"state": "active", "owner_pid": pid, "owner_start": token, "observed_at": "2000-01-01T00:00:00+00:00"}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-live\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker):
                self.assertEqual(VOLUMES.remove_unused(), [])

    def test_owner_probe_failure_is_safe_and_keeps_active_volume(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            usage = root / "usage.json"
            lock = root / "usage.lock"
            usage.write_text(json.dumps({"kuc-coverage-target-probe": {"state": "active", "owner_pid": os.getpid(), "owner_start": "unavailable", "observed_at": "2000-01-01T00:00:00+00:00"}}))
            def fake_docker(*args: str) -> str:
                if args[:3] == ("volume", "ls", "--format"):
                    return "kuc-coverage-target-probe\n"
                if args[:3] == ("system", "df", "-v"):
                    return "[]"
                return ""
            with patch.object(VOLUMES, "USAGE", usage), patch.object(VOLUMES, "USAGE_LOCK", lock), patch.object(VOLUMES, "docker", fake_docker), patch.object(VOLUMES, "process_start_token", return_value=None):
                self.assertEqual(VOLUMES.remove_unused(), [])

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
