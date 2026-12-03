from __future__ import annotations

import hashlib
import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import MagicMock, patch


MODULE_PATH = Path(__file__).parent / "release" / "metadata_pipeline.py"
SPEC = importlib.util.spec_from_file_location("metadata_pipeline", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class MetadataPipelineTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-metadata-pipeline-")
        self.repo = Path(self.temp.name)
        subprocess.run(("git", "init", "-q", str(self.repo)), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.name", "test"), check=True)
        self.write_tree("0.7.1")
        self.base = self.commit("base")

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write_tree(self, version: str, extra: str = "") -> None:
        (self.repo / "Cargo.toml").write_text(
            "[workspace]\nmembers = []\n\n[workspace.package]\n"
            f'version = "{version}"\n\n[workspace.dependencies]\n'
            f'katana-ui-core = {{ version = "{version}", path = "crates/katana-ui-core" }}\n',
            encoding="utf-8",
        )
        (self.repo / "Cargo.lock").write_text(
            "version = 4\n\n" + "\n\n".join(
                f'[[package]]\nname = "{name}"\nversion = "{version}"'
                for name in MODULE.LOCK_PACKAGES
            ) + "\n",
            encoding="utf-8",
        )
        (self.repo / "src").mkdir(exist_ok=True)
        (self.repo / "src/lib.rs").write_text(f"pub const VALUE: &str = \"stable\";{extra}\n", encoding="utf-8")

    def commit(self, message: str, *, allow_empty: bool = False) -> str:
        subprocess.run(("git", "-C", str(self.repo), "add", "-A"), check=True)
        command = ["git", "-C", str(self.repo), "commit", "-qm", message]
        if allow_empty:
            command.insert(-2, "--allow-empty")
        subprocess.run(command, check=True)
        return subprocess.check_output(("git", "-C", str(self.repo), "rev-parse", "HEAD"), text=True).strip()

    def test_semantic_digest_accepts_only_version_cells(self) -> None:
        before = MODULE.semantic_digest(self.repo, self.base)
        self.write_tree("0.7.2")
        head = self.commit("metadata patch")
        self.assertEqual(before, MODULE.semantic_digest(self.repo, head))

    def test_semantic_digest_batch_read_matches_legacy_blob_reads(self) -> None:
        evidence_spec = importlib.util.spec_from_file_location("metadata-evidence-reference", MODULE_PATH.parent / "metadata_evidence.py")
        assert evidence_spec is not None and evidence_spec.loader is not None
        evidence = importlib.util.module_from_spec(evidence_spec)
        evidence_spec.loader.exec_module(evidence)
        digest = hashlib.sha256()
        for path, (mode, object_id) in sorted(evidence.tree_blobs(self.repo, self.base).items()):
            raw = subprocess.check_output(("git", "-C", str(self.repo), "cat-file", "blob", object_id))
            digest.update(path.encode("utf-8", "surrogateescape"))
            digest.update(b"\0")
            digest.update(mode.encode("ascii"))
            digest.update(b"\0")
            digest.update(MODULE.normalized_blob(path, raw))
            digest.update(b"\0")
        self.assertEqual(digest.hexdigest(), MODULE.semantic_digest(self.repo, self.base))

    def test_semantic_digest_rejects_product_and_mode_mutations(self) -> None:
        before = MODULE.semantic_digest(self.repo, self.base)
        self.write_tree("0.7.2", extra=" // changed")
        product = self.commit("product mutation")
        self.assertNotEqual(before, MODULE.semantic_digest(self.repo, product))
        path = self.repo / "src/lib.rs"
        path.chmod(0o755)
        mode = self.commit("mode mutation")
        self.assertNotEqual(MODULE.semantic_digest(self.repo, product), MODULE.semantic_digest(self.repo, mode))

    def test_run_checks_rejects_mixed_automation_before_running_commands(self) -> None:
        class Evidence:
            @staticmethod
            def metadata_only_failures(_repo: Path, _base: str, _head: str) -> list[str]:
                return ["metadata reuse rejects changed product input: scripts/release/validation_scope.py"]

        with patch.object(MODULE, "load_module", return_value=Evidence):
            with self.assertRaisesRegex(ValueError, "validation_scope.py"):
                MODULE.run_checks(self.repo, self.base, self.base, "release/v0.7.1")

    def test_parent_source_may_match_a_squash_merge_tree_but_not_a_mutation(self) -> None:
        source = self.commit("equivalent source", allow_empty=True)
        self.assertNotEqual(source, self.base)
        self.assertTrue(MODULE.parent_source_matches_base(self.repo, source, self.base))
        (self.repo / "src/lib.rs").write_text("pub const VALUE: &str = \"different\";\n", encoding="utf-8")
        changed = self.commit("merged mutation")
        self.assertFalse(MODULE.parent_source_matches_base(self.repo, source, changed))

    def test_parent_proof_rejects_a_run_not_bound_to_an_equivalent_base_tree(self) -> None:
        (self.repo / "src/lib.rs").write_text("pub const VALUE: &str = \"other\";\n", encoding="utf-8")
        other = self.commit("other source")
        run = {
            "id": 11,
            "event": "pull_request",
            "head_sha": other,
            "head_branch": "release/v0.7.1",
            "path": MODULE.PARENT_WORKFLOW,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }
        with (
            patch.object(MODULE, "api_run", return_value=run),
            patch.object(MODULE, "download_parent_evidence") as download,
        ):
            with self.assertRaises(ValueError):
                MODULE.parent_evidence(self.repo, "owner/repo", self.base, "11")
        download.assert_not_called()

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
            patch.object(MODULE, "parent_run_ids", return_value=(("11", self.base), ("12", self.base))),
            patch.object(MODULE, "api_run", return_value=run),
            patch.object(MODULE, "checkout_version", return_value="0.7.1"),
            patch.object(MODULE, "parent_source_matches_base", return_value=True),
            patch.object(MODULE, "download_parent_evidence", return_value={"run_id": "11"}),
            patch.object(MODULE, "load_module", return_value=ReusableEvidence),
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
            patch.object(MODULE, "parent_run_ids", return_value=(("11", old), ("12", self.base))),
            patch.object(MODULE, "api_run", return_value=related),
            patch.object(MODULE, "ensure_commit_available", side_effect=(False, True)) as available,
            patch.object(MODULE, "checkout_version", return_value="0.7.1"),
            patch.object(MODULE, "parent_source_matches_base", return_value=True),
            patch.object(MODULE, "download_parent_evidence", return_value={"run_id": "12"}) as download,
            patch.object(MODULE, "load_module", return_value=ReusableEvidence),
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
            patch.object(MODULE, "parent_run_ids", return_value=(("11", self.base), ("12", self.base))),
            patch.object(MODULE, "api_run", side_effect=(unrelated, related)),
            patch.object(MODULE, "ensure_commit_available", return_value=True),
            patch.object(MODULE, "checkout_version", return_value="0.7.1"),
            patch.object(MODULE, "parent_source_matches_base", return_value=True),
            patch.object(MODULE, "download_parent_evidence", return_value={"run_id": "12"}) as download,
            patch.object(MODULE, "load_module", return_value=ReusableEvidence),
        ):
            evidence, run = MODULE.parent_evidence(self.repo, "owner/repo", self.base)
        self.assertEqual({"run_id": "12"}, evidence)
        self.assertEqual(related, run)
        download.assert_called_once_with("owner/repo", "12")

        with (
            patch.object(MODULE, "api_run", return_value=unrelated),
            patch.object(MODULE, "ensure_commit_available", return_value=True),
            patch.object(MODULE, "checkout_version", return_value="0.7.1"),
        ):
            with self.assertRaisesRegex(ValueError, "untrusted branch or workflow"):
                MODULE.parent_evidence(self.repo, "owner/repo", self.base, "11")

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
            patch.object(MODULE, "parent_run_ids", return_value=(("11", old_source), ("12", self.base))),
            patch.object(MODULE, "api_run", return_value=related),
            patch.object(MODULE, "load_module", side_effect=lambda filename, _name: ScopeEvidence if filename == "metadata_evidence.py" else ReusableEvidence),
            patch.object(MODULE, "ensure_commit_available", return_value=True),
            patch.object(MODULE, "checkout_version", return_value="0.7.1"),
            patch.object(MODULE, "parent_source_matches_base", return_value=True) as matches,
            patch.object(MODULE, "download_parent_evidence", return_value={"run_id": "12"}) as download,
        ):
            evidence, run = MODULE.parent_evidence(self.repo, "owner/repo", self.base)

        self.assertEqual({"run_id": "12"}, evidence)
        self.assertEqual(related, run)
        matches.assert_called_once()
        download.assert_called_once_with("owner/repo", "12")

    def test_attestation_candidate_must_bind_the_exact_head_and_version(self) -> None:
        value = {"current": {"base_sha": self.base, "source_sha": self.base, "candidate_version": "v0.7.2"}}
        with patch.object(MODULE, "checkout_version", return_value="0.7.2"):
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
        with patch.object(MODULE, "download_run_json_artifact", return_value=artifact):
            self.assertEqual(artifact, MODULE.authoritative_current_attestation("owner/repo", "22"))
        with patch.object(MODULE, "download_run_json_artifact", return_value={"current": {"run_id": "23"}}):
            with self.assertRaises(ValueError):
                MODULE.authoritative_current_attestation("owner/repo", "22")

    def test_parent_evidence_download_streams_api_stdout_without_an_output_flag(self) -> None:
        bundle = MagicMock()
        bundle.namelist.return_value = ["release-evidence.json"]
        bundle.read.return_value = b'{"run_id": "11"}'
        artifacts = '{"artifacts": [{"id": 7, "name": "kuc-release-check-evidence", "expired": false}]}'
        with (
            patch.object(
                MODULE.subprocess,
                "run",
                side_effect=(
                    subprocess.CompletedProcess(("gh", "api"), 0, stdout=artifacts),
                    subprocess.CompletedProcess(("gh", "api"), 0),
                ),
            ) as command,
            patch.object(MODULE.zipfile, "ZipFile") as zip_file,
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

    def test_publication_tree_rejects_a_version_only_mutation_after_attestation(self) -> None:
        self.write_tree("0.7.2")
        head = self.commit("attested metadata patch")
        self.write_tree("0.7.3")
        merge = self.commit("publication version mutation")
        with self.assertRaises(ValueError):
            MODULE.require_publication_tree(self.repo, head, merge)


if __name__ == "__main__":
    unittest.main()
