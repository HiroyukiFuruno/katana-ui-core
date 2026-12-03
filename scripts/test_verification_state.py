from __future__ import annotations

import json
from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "scripts/release"))
import verification_state as state


class VerificationStateTests(unittest.TestCase):
    def test_code_review_receipt_requires_completed_matching_head(self) -> None:
        body = (
            "<!-- codex-review-state:v1 "
            '{"code_review":{"commit_sha":"' + "a" * 40 + '","has_any_findings":false,'
            '"has_unresolved_findings":false,"status":"completed"}} -->'
        )
        self.assertTrue(state.review_receipt_matches(body, "a" * 40))
        self.assertFalse(state.review_receipt_matches(body, "b" * 40))
        self.assertFalse(
            state.review_receipt_matches(
                body.replace('"status":"completed"', '"status":"in_progress"'),
                "a" * 40,
            )
        )

    def test_paginated_review_threads_require_zero_unresolved(self) -> None:
        pages = [
            {"data": {"repository": {"pullRequest": {"reviewThreads": {"nodes": [{"isResolved": True}]}}}}},
            {"data": {"repository": {"pullRequest": {"reviewThreads": {"nodes": [{"isResolved": False}]}}}}},
        ]
        self.assertEqual(state.unresolved_thread_count(pages), 1)

    def test_latest_trusted_review_state_for_head_controls_admission(self) -> None:
        completed = (
            "<!-- codex-review-state:v1 {\"code_review\":{\"commit_sha\":\""
            + "a" * 40
            + "\",\"has_unresolved_findings\":false,\"status\":\"completed\"}} -->"
        )
        pending = completed.replace('"status":"completed"', '"status":"in_progress"')
        comments = [
            {"id": 1, "updated_at": "2026-11-29T00:00:00Z", "user": {"login": state.TRUSTED_BOT, "type": "Bot"}, "body": completed},
            {"id": 2, "updated_at": "2026-11-29T00:01:00Z", "user": {"login": state.TRUSTED_BOT, "type": "Bot"}, "body": pending},
        ]
        self.assertFalse(state.latest_review_complete(comments, "a" * 40))

    def test_digest_ignores_receipt_but_rejects_source_changes_and_dirty_worktree(self) -> None:
        with temp_git_repository() as repo:
            initial = state.input_digest(repo)
            receipt = repo / "ci/local-verification.json"
            receipt.parent.mkdir()
            receipt.write_text("{}\n", encoding="utf-8")
            self.assertEqual(initial, state.input_digest(repo))
            self.assertFalse(state.worktree_clean(repo))
            git(repo, "add", "ci/local-verification.json")
            git(repo, "commit", "-m", "record receipt")
            self.assertTrue(state.worktree_clean(repo))
            (repo / "crates/core.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
            self.assertFalse(state.worktree_clean(repo))
            self.assertNotEqual(initial, state.input_digest(repo))

    def test_digest_excludes_documentation_but_includes_unknown_tracked_config(self) -> None:
        with temp_git_repository() as repo:
            (repo / "docs").mkdir()
            (repo / "docs/evidence.md").write_text("evidence\n", encoding="utf-8")
            (repo / "build.rs").write_text("fn main() {}\n", encoding="utf-8")
            git(repo, "add", ".")
            git(repo, "commit", "-m", "add tracked inputs")
            initial = state.input_digest(repo)
            (repo / "docs/evidence.md").write_text("updated evidence\n", encoding="utf-8")
            self.assertEqual(initial, state.input_digest(repo))
            (repo / "build.rs").write_text("fn main() { println!(\"changed\"); }\n", encoding="utf-8")
            self.assertNotEqual(initial, state.input_digest(repo))

    def test_verify_accepts_post_test_receipt_commit_when_digest_matches_current_tree(self) -> None:
        with temp_git_repository() as repo:
            digest = state.input_digest(repo)
            manifest = state.tracked_input_manifest(repo)
            context = state.local_context(repo)
            receipt = repo / "ci/local-verification.json"
            receipt.parent.mkdir()
            receipt.write_text(
                json.dumps(
                    {
                        "schema_version": state.SCHEMA_VERSION,
                        "input_digest": digest,
                        "input_digest_before": digest,
                        "input_digest_after": digest,
                        "tracked_input_manifest": manifest,
                        "product_digest": state.product_digest_from_manifest(manifest),
                        "environment_digest": state.context_digest(context),
                        "worktree_clean": True,
                        "pipeline": [{
                            "name": state.APPROVED_PIPELINE[0],
                            "command": list(state.APPROVED_PIPELINE[1]),
                            "exit_code": 0,
                        }],
                        "local_context": state.local_context(repo),
                    }
                ),
                encoding="utf-8",
            )
            git(repo, "add", "ci/local-verification.json")
            git(repo, "commit", "-m", "record receipt")
            flags = state.verify_local_receipt(repo, receipt)
            self.assertTrue(flags["worktree_clean"])
            self.assertTrue(flags["input_digest_matches"])
            self.assertTrue(flags["pipeline_passed"])

    def test_verify_rejects_fake_pipeline_and_boolean_exit_code(self) -> None:
        with temp_git_repository() as repo:
            digest = state.input_digest(repo)
            receipt = repo / "ci/local-verification.json"
            receipt.parent.mkdir()
            receipt.write_text(json.dumps({
                "schema_version": state.SCHEMA_VERSION,
                "input_digest": digest,
                "pipeline": [{"name": "fake", "command": ["true"], "exit_code": False}],
                "local_context": state.local_context(repo),
            }), encoding="utf-8")
            git(repo, "add", "ci/local-verification.json")
            git(repo, "commit", "-m", "fake receipt")
            self.assertFalse(state.verify_local_receipt(repo, receipt)["pipeline_passed"])

    def test_missing_before_and_after_observations_do_not_establish_a_test_flag(self) -> None:
        with temp_git_repository() as repo:
            receipt = repo / "ci/local-verification.json"
            receipt.parent.mkdir()
            receipt.write_text(json.dumps({
                "schema_version": state.SCHEMA_VERSION,
                "input_digest": state.input_digest(repo),
                "pipeline": [{
                    "name": state.APPROVED_PIPELINE[0],
                    "command": list(state.APPROVED_PIPELINE[1]),
                    "exit_code": 0,
                }],
            }), encoding="utf-8")
            flags = state.verify_local_receipt(repo, receipt, require_context=False)
            self.assertFalse(flags["input_digest_matches"])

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
                patch.object(state, "gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(state.subprocess, "run", side_effect=download),
                patch.object(state, "verify_metadata_attestation", return_value=True) as verify,
            ):
                self.assertTrue(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))
                verify.assert_called_once()

            with (
                patch.object(state, "gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(state.subprocess, "run", side_effect=download),
                patch.object(state, "verify_metadata_attestation", return_value=False),
            ):
                self.assertFalse(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))

            with (
                patch.object(state, "gh_json", side_effect=(pull_request, {"workflow_runs": [run]})),
                patch.object(state.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "", "")),
            ):
                self.assertFalse(state.metadata_only_trusted_admission(repo, "owner/repository", 195, head))

            mismatched = {"base": {"sha": "f" * 40}, "head": {"sha": head, "ref": "release/v0.7.6"}}
            with patch.object(state, "gh_json", return_value=mismatched):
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

@contextmanager
def temp_git_repository():
    with tempfile.TemporaryDirectory() as directory:
        repo = Path(directory) / "repository"
        repo.mkdir()
        git(repo, "init", "--quiet")
        git(repo, "config", "user.email", "test@example.invalid")
        git(repo, "config", "user.name", "Verification Test")
        (repo / "crates").mkdir()
        (repo / "Cargo.lock").write_text("lock\n", encoding="utf-8")
        (repo / "Justfile").write_text("check:\n    true\n", encoding="utf-8")
        (repo / "crates/core.rs").write_text("pub fn stable() {}\n", encoding="utf-8")
        git(repo, "add", ".")
        git(repo, "commit", "-m", "initial")
        with test_tool_identities():
            yield repo


@contextmanager
def test_tool_identities():
    """local_context の fail-closed な実ツール検出をテスト環境でも満たす。"""
    with tempfile.TemporaryDirectory() as directory:
        tool_dir = Path(directory)
        for name in ("rtk", "just"):
            executable = tool_dir / (name + (".cmd" if os.name == "nt" else ""))
            executable.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            executable.chmod(0o755)
        original_path = os.environ["PATH"]
        os.environ["PATH"] = f"{tool_dir}{os.pathsep}{original_path}"
        try:
            yield
        finally:
            os.environ["PATH"] = original_path


def git(repo: Path, *arguments: str) -> None:
    subprocess.run(["git", *arguments], cwd=repo, check=True, capture_output=True, text=True)


if __name__ == "__main__":
    unittest.main()
