from __future__ import annotations
from pathlib import Path
import subprocess
import sys
from unittest.mock import patch
import verification_state as state
from .context import REPO
from .tool_identities import git, temp_git_repository


class MergeRequiresTrueCiResultMethods:
    def test_merge_requires_true_ci_result(self) -> None:
        local = {
            "receipt_valid": True,
            "worktree_clean": True,
            "input_digest_matches": True,
            "pipeline_passed": True,
            "documentation_passed": True,
            "local_context_matches": True,
            "review_complete": True,
            "actual_head_sha": "a" * 40,
        }
        self.assertFalse(state.merge_accepted(local, "a" * 40, {"full_ci_passed": False}))

    def test_full_gate_can_use_cross_platform_local_receipt_without_ready_admission(self) -> None:
        flags = {
            "receipt_valid": True,
            "worktree_clean": True,
            "input_digest_matches": True,
            "pipeline_passed": True,
            "documentation_passed": True,
            "local_context_matches": False,
        }
        self.assertFalse(state.local_accepted(flags))
        self.assertTrue(state.local_accepted(flags, require_context=False))
        flags["input_digest_matches"] = False
        self.assertFalse(state.local_accepted(flags, require_context=False))
        self.assertTrue(state.local_accepted(flags, require_context=False, metadata_admitted=True))
        self.assertFalse(flags["input_digest_matches"])

    def test_metadata_admission_does_not_bypass_review_or_ci_at_merge(self) -> None:
        local = {
            "receipt_valid": True,
            "worktree_clean": True,
            "input_digest_matches": False,
            "pipeline_passed": True,
            "documentation_passed": True,
            "local_context_matches": True,
            "review_complete": False,
            "actual_head_sha": "a" * 40,
        }
        self.assertFalse(state.merge_accepted(local, "a" * 40, {"full_ci_passed": True}, metadata_admitted=True))

    def test_metadata_admission_requires_artifact_verifier_and_rejects_missing_or_invalid_artifact(self) -> None:
        with temp_git_repository() as repo:
            (repo / "Cargo.toml").write_text("base\n", encoding="utf-8")
            git(repo, "add", "Cargo.toml")
            git(repo, "commit", "-m", "base manifest")
            (repo / "Cargo.toml").write_text("metadata\n", encoding="utf-8")
            (repo / "Cargo.lock").write_text("metadata lock\n", encoding="utf-8")
            git(repo, "add", "Cargo.toml", "Cargo.lock")
            git(repo, "commit", "-m", "metadata change")
            base = subprocess.check_output(("git", "-C", str(repo), "rev-parse", "HEAD^"), text=True).strip()
            head = subprocess.check_output(("git", "-C", str(repo), "rev-parse", "HEAD"), text=True).strip()
            pull_request = {"base": {"sha": base}, "head": {"sha": head, "ref": "release/v0.7.6"}}
            run = {
                "id": 123,
                "head_sha": head,
                "event": "pull_request_target",
                "path": ".github/workflows/metadata-attestation-admission.yml",
                "status": "completed",
                "conclusion": "success",
                "repository": {"full_name": "owner/repository"},
            }
            real_run = subprocess.run

            def download(command, *args, **kwargs):
                values = list(command)
                if values[:3] == ["gh", "run", "download"]:
                    output_dir = Path(values[-1])
                    (output_dir / "metadata-attestation.json").write_text("{}\n", encoding="utf-8")
                    return subprocess.CompletedProcess(command, 0, "", "")
                return real_run(command, *args, **kwargs)

            with (
                patch("verification_state_review_receipt_state.gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(subprocess, "run", side_effect=download),
                patch("verification_state_review_receipt_state.verify_metadata_attestation", return_value=True) as verify,
            ):
                self.assertTrue(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))
                verify.assert_called_once()

            with (
                patch("verification_state_review_receipt_state.gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(subprocess, "run", side_effect=download),
                patch("verification_state_review_receipt_state.verify_metadata_attestation", return_value=False),
            ):
                self.assertFalse(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))

            with (
                patch("verification_state_review_receipt_state.gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", "")),
            ):
                self.assertFalse(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))

            mismatched = {"base": {"sha": "f" * 40}, "head": {"sha": head, "ref": "release/v0.7.6"}}
            with patch("verification_state_review_receipt_state.gh_json", return_value=mismatched):
                self.assertFalse(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))

    def test_inspect_arguments_do_not_require_verify_mode_flags(self) -> None:
        args = state.parse_args(["inspect", "--repository", "owner/repository", "--pr-number", "163"])
        self.assertFalse(state.requires_local_context(args))

    def test_full_gate_context_skip_and_checkout_binding_are_fail_closed(self) -> None:
        with temp_git_repository() as repo:
            self.assertEqual(state.context_matches({}, repo, require_context=False), "not_required")
        self.assertTrue(state.checkout_matches("merge" * 10, "head" * 10, {"GITHUB_ACTIONS": "true", "GITHUB_SHA": "merge" * 10}))
        self.assertFalse(state.checkout_matches("other" * 10, "head" * 10, {"GITHUB_ACTIONS": "true", "GITHUB_SHA": "merge" * 10}))
        self.assertTrue(state.checkout_matches("head" * 10, "head" * 10, {}))
        self.assertFalse(state.checkout_matches("merge" * 10, "head" * 10, {}))

    def test_cli_rejects_missing_receipt_before_live_github_lookup(self) -> None:
        with temp_git_repository() as repo:
            result = subprocess.run(
                [
                    sys.executable,
                    str(REPO / "scripts/release/verification_state.py"),
                    "--repo", str(repo),
                    "verify", "--full-gate", "--repository", "owner/repository", "--pr-number", "163",
                    "--expected-pr-head", "a" * 40,
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(result.returncode, 1)
            self.assertIn('"receipt_present": false', result.stdout)
            self.assertNotIn("GitHub inspection unavailable", result.stderr)

    def test_pipeline_records_actual_process_exit(self) -> None:
        with temp_git_repository() as repo:
            successful = state.run_pipeline(repo, ("success", (sys.executable, "-c", "raise SystemExit(0)")))
            failed = state.run_pipeline(repo, ("failure", (sys.executable, "-c", "raise SystemExit(23)")))
            self.assertEqual(successful["exit_code"], 0)
            self.assertEqual(failed["exit_code"], 23)
