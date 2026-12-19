from __future__ import annotations
import zipfile
import importlib.util
import subprocess
from pathlib import Path
from unittest.mock import MagicMock, patch
from .context import MODULE, MODULE_PATH


class AutoParentSearchPrefiltersProductHistoryBeforeSemanticDigestMethods:
    def test_auto_parent_search_prefilters_product_history_before_semantic_digest(self) -> None:
        (self.repo / "src/lib.rs").write_text("pub const VALUE: &str = \"old\";\n", encoding="utf-8")
        old_source = self.commit("old product source")
        related = {
            "event": "pull_request",
            "head_sha": self.base,
            "head_branch": "release/v0.7.1",
            "path": MODULE.PARENT_WORKFLOW,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }
        old_run = {**related, "head_sha": old_source}

        class ScopeEvidence:
            @staticmethod
            def tree_blobs(repo: Path, revision: str) -> dict[str, tuple[str, str]]:
                spec = importlib.util.spec_from_file_location("scope-evidence", MODULE_PATH.parent / "metadata_evidence.py")
                assert spec is not None and spec.loader is not None
                module = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                return module.tree_blobs(repo, revision)

        class ReusableEvidence:
            @staticmethod
            def content_digest_at_revision(_repo: Path, _sha: str) -> str:
                return "digest"

            @staticmethod
            def reuse_failures(*_args: object) -> list[str]:
                return []

        with (
            patch("metadata_pipeline_parent_evidence.parent_run_ids", return_value=(("11", old_source), ("12", self.base))),
            patch("metadata_pipeline_parent_evidence.api_run", return_value=related),
            patch("metadata_pipeline_parent_evidence.load_module", side_effect=lambda filename, _name: ScopeEvidence if filename == "metadata_evidence.py" else ReusableEvidence),
            patch("metadata_pipeline_parent_evidence.ensure_commit_available", return_value=True),
            patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.1"),
            patch("metadata_pipeline_parent_evidence.parent_source_matches_base", return_value=True) as matches,
            patch("metadata_pipeline_parent_evidence.download_parent_evidence", return_value={"run_id": "12"}) as download,
        ):
            evidence, run = MODULE.parent_evidence(self.repo, "owner/repo", self.base)

        self.assertEqual({"run_id": "12"}, evidence)
        self.assertEqual(related, run)
        matches.assert_called_once()
        download.assert_called_once_with("owner/repo", "12")

    def test_attestation_candidate_must_bind_the_exact_head_and_version(self) -> None:
        value = {"current": {"base_sha": self.base, "source_sha": self.base, "candidate_version": "v0.7.2"}}
        with patch("metadata_pipeline_parent_evidence.checkout_version", return_value="0.7.2"):
            MODULE.require_attestation_candidate(value, self.repo, self.base, self.base)
            value["current"]["source_sha"] = "f" * 40
            with self.assertRaises(ValueError):
                MODULE.require_attestation_candidate(value, self.repo, self.base, self.base)
            value["current"]["source_sha"] = self.base
            value["current"]["candidate_version"] = "v0.7.3"
            with self.assertRaises(ValueError):
                MODULE.require_attestation_candidate(value, self.repo, self.base, self.base)
            value["current"]["candidate_version"] = "v0.7.2"
            value["current"]["base_sha"] = "e" * 40
            with self.assertRaises(ValueError):
                MODULE.require_attestation_candidate(value, self.repo, self.base, self.base)

    def test_candidate_requires_base_ancestry_and_merge_first_parent(self) -> None:
        self.write_tree("0.7.2")
        head = self.commit("candidate")
        MODULE.require_ancestor(self.repo, self.base, head)
        with self.assertRaises(ValueError):
            MODULE.require_ancestor(self.repo, head, self.base)
        with self.assertRaises(ValueError):
            MODULE.require_merge_first_parent(self.repo, "e" * 40, head)

    def test_metadata_artifact_rejects_expired_and_duplicate_entries(self) -> None:
        expired = {"artifacts": [{"id": 11, "name": MODULE.METADATA_ARTIFACT_NAME, "expired": True}]}
        duplicate = {"artifacts": [
            {"id": 11, "name": MODULE.METADATA_ARTIFACT_NAME, "expired": False},
            {"id": 12, "name": MODULE.METADATA_ARTIFACT_NAME, "expired": False},
        ]}
        for payload in (expired, duplicate):
            with self.subTest(payload=payload):
                with self.assertRaises(ValueError):
                    MODULE.unexpired_artifact_id(payload, MODULE.METADATA_ARTIFACT_NAME)

    def test_metadata_artifact_must_match_input_and_its_current_run(self) -> None:
        artifact = {"current": {"run_id": "22", "source_sha": self.base}}
        self.assertEqual(artifact, MODULE.require_authoritative_attestation(artifact, artifact))
        changed = {"current": {"run_id": "22", "source_sha": "f" * 40}}
        with self.assertRaises(ValueError):
            MODULE.require_authoritative_attestation(changed, artifact)
        with patch("metadata_pipeline_load_module.download_run_json_artifact", return_value=artifact):
            self.assertEqual(artifact, MODULE.authoritative_current_attestation("owner/repo", "22"))
        with patch("metadata_pipeline_load_module.download_run_json_artifact", return_value={"current": {"run_id": "23"}}):
            with self.assertRaises(ValueError):
                MODULE.authoritative_current_attestation("owner/repo", "22")

    def test_parent_evidence_download_streams_api_stdout_without_an_output_flag(self) -> None:
        bundle = MagicMock()
        bundle.namelist.return_value = ["release-evidence.json"]
        bundle.read.return_value = b'{"run_id": "11"}'
        artifacts = '{"artifacts": [{"id": 7, "name": "kuc-release-check-evidence", "expired": false}]}'
        with (
            patch.object(
                subprocess,
                "run",
                side_effect=(
                    subprocess.CompletedProcess(("gh", "api"), 0, stdout=artifacts),
                    subprocess.CompletedProcess(("gh", "api"), 0),
                ),
            ) as command,
            patch.object(zipfile, "ZipFile") as zip_file,
        ):
            zip_file.return_value.__enter__.return_value = bundle
            self.assertEqual(
                {"run_id": "11"},
                MODULE.download_run_json_artifact("owner/repo", "11", MODULE.ARTIFACT_NAME, "release-evidence.json"),
            )
        download = command.call_args_list[1]
        self.assertEqual(
            ("gh", "api", "repos/owner/repo/actions/artifacts/7/zip"),
            download.args[0],
        )
        self.assertNotIn("--output", download.args[0])
        self.assertIn("stdout", download.kwargs)

    def test_publication_tree_must_match_the_attested_head_semantically(self) -> None:
        self.write_tree("0.7.2")
        head = self.commit("metadata patch")
        self.assertEqual(MODULE.semantic_digest(self.repo, self.base), MODULE.semantic_digest(self.repo, head))
        (self.repo / "src/lib.rs").write_text("pub const VALUE: &str = \"merged mutation\";\n", encoding="utf-8")
        merge = self.commit("merge mutation")
        with self.assertRaises(ValueError):
            MODULE.require_publication_tree(self.repo, head, merge)
