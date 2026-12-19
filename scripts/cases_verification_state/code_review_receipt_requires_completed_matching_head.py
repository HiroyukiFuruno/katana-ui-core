from __future__ import annotations
import json
import verification_state as state
from .tool_identities import git, temp_git_repository


class CodeReviewReceiptRequiresCompletedMatchingHeadMethods:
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
