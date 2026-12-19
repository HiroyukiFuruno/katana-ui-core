from __future__ import annotations
import json
import os
from pathlib import Path
from coverage_source import strict_source
import subprocess
import tempfile
from unittest.mock import patch
from .context import ADMISSION, RELEASE_PREFLIGHT, REPO, STRICT_COVERAGE


class FullGateAdmissionBindsScopedCheckoutToPrHeadMethods:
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
        self.assertIn("export CARGO_PROFILE_TEST_OPT_LEVEL=0", strict_source(STRICT_COVERAGE))
        self.assertIn(
            'KUC_COVERAGE_EPHEMERAL_CLEANUP=1 bash scripts/coverage/prepare-ci-storage.sh',
            (REPO / "Justfile").read_text(),
        )
