from __future__ import annotations
import hashlib
import importlib.util
import subprocess
import tempfile
from pathlib import Path
from unittest.mock import MagicMock, patch
from .context import MODULE, MODULE_PATH


class SetUpMethods:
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

        with patch("metadata_pipeline_parent_evidence.load_module", return_value=Evidence):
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
            patch("metadata_pipeline_parent_evidence.api_run", return_value=run),
            patch("metadata_pipeline_parent_evidence.download_parent_evidence") as download,
        ):
            with self.assertRaises(ValueError):
                MODULE.parent_evidence(self.repo, "owner/repo", self.base, "11")
        download.assert_not_called()
