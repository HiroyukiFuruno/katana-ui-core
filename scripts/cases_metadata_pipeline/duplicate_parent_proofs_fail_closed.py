from __future__ import annotations
from pathlib import Path
from unittest.mock import MagicMock, patch
from .context import MODULE


class DuplicateParentProofsFailClosedMethods:
    def test_duplicate_parent_proofs_fail_closed(self) -> None:
        run = {
            "event": "pull_request",
            "head_sha": self.base,
            "head_branch": "release/v0.7.1",
            "path": MODULE.PARENT_WORKFLOW,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }

        class ReusableEvidence:
            @staticmethod
            def tree_blobs(_repo: Path, _revision: str) -> dict[str, tuple[str, str]]:
                return {"Cargo.toml": ("100644", "manifest"), "Cargo.lock": ("100644", "lock")}

            @staticmethod
            def content_digest_at_revision(_repo: Path, _sha: str) -> str:
                return "digest"

            @staticmethod
            def reuse_failures(*_args: object) -> list[str]:
                return []

        with (
            patch("metadata_pipeline_parent_evidence.parent_run_ids", return_value=(("11", self.base), ("12", self.base))),
            patch("metadata_pipeline_parent_evidence.api_run", return_value=run),
            patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.1"),
            patch("metadata_pipeline_parent_evidence.parent_source_matches_base", return_value=True),
            patch("metadata_pipeline_parent_evidence.download_parent_evidence", return_value={"run_id": "11"}),
            patch("metadata_pipeline_parent_evidence.load_module", return_value=ReusableEvidence),
        ):
            with self.assertRaises(ValueError):
                MODULE.parent_evidence(self.repo, "owner/repo", self.base)

    def test_unavailable_old_parent_run_is_skipped_before_a_related_candidate(self) -> None:
        old = "a" * 40
        related = {
            "event": "pull_request",
            "head_sha": self.base,
            "head_branch": "release/v0.7.1",
            "path": MODULE.PARENT_WORKFLOW,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }

        class ReusableEvidence:
            @staticmethod
            def tree_blobs(_repo: Path, _revision: str) -> dict[str, tuple[str, str]]:
                return {"Cargo.toml": ("100644", "manifest"), "Cargo.lock": ("100644", "lock")}

            @staticmethod
            def content_digest_at_revision(_repo: Path, _sha: str) -> str:
                return "digest"

            @staticmethod
            def reuse_failures(*_args: object) -> list[str]:
                return []

        old_run = {**related, "head_sha": old}
        with (
            patch("metadata_pipeline_parent_evidence.parent_run_ids", return_value=(("11", old), ("12", self.base))),
            patch("metadata_pipeline_parent_evidence.api_run", return_value=related),
            patch("metadata_pipeline_parent_evidence.ensure_commit_available", side_effect=(False, True)) as available,
            patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.1"),
            patch("metadata_pipeline_parent_evidence.parent_source_matches_base", return_value=True),
            patch("metadata_pipeline_parent_evidence.download_parent_evidence", return_value={"run_id": "12"}) as download,
            patch("metadata_pipeline_parent_evidence.load_module", return_value=ReusableEvidence),
        ):
            evidence, run = MODULE.parent_evidence(self.repo, "owner/repo", self.base)
        self.assertEqual({"run_id": "12"}, evidence)
        self.assertEqual(related, run)
        self.assertEqual(2, available.call_count)
        download.assert_called_once_with("owner/repo", "12")

    def test_unrelated_parent_run_is_skipped_before_a_related_candidate(self) -> None:
        related = {
            "event": "pull_request",
            "head_sha": self.base,
            "head_branch": "release/v0.7.1",
            "path": MODULE.PARENT_WORKFLOW,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }

        class ReusableEvidence:
            @staticmethod
            def tree_blobs(_repo: Path, _revision: str) -> dict[str, tuple[str, str]]:
                return {"Cargo.toml": ("100644", "manifest"), "Cargo.lock": ("100644", "lock")}

            @staticmethod
            def content_digest_at_revision(_repo: Path, _sha: str) -> str:
                return "digest"

            @staticmethod
            def reuse_failures(*_args: object) -> list[str]:
                return []

        unrelated = {**related, "head_branch": "release/v9.9.9"}
        with (
            patch("metadata_pipeline_parent_evidence.parent_run_ids", return_value=(("11", self.base), ("12", self.base))),
            patch("metadata_pipeline_parent_evidence.api_run", side_effect=(unrelated, related)),
            patch("metadata_pipeline_parent_evidence.ensure_commit_available", return_value=True),
            patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.1"),
            patch("metadata_pipeline_parent_evidence.parent_source_matches_base", return_value=True),
            patch("metadata_pipeline_parent_evidence.download_parent_evidence", return_value={"run_id": "12"}) as download,
            patch("metadata_pipeline_parent_evidence.load_module", return_value=ReusableEvidence),
        ):
            evidence, run = MODULE.parent_evidence(self.repo, "owner/repo", self.base)
        self.assertEqual({"run_id": "12"}, evidence)
        self.assertEqual(related, run)
        download.assert_called_once_with("owner/repo", "12")

        with (
            patch("metadata_pipeline_parent_evidence.api_run", return_value=unrelated),
            patch("metadata_pipeline_parent_evidence.ensure_commit_available", return_value=True),
            patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.1"),
        ):
            with self.assertRaisesRegex(ValueError, "untrusted branch or workflow"):
                MODULE.parent_evidence(self.repo, "owner/repo", self.base, "11")
