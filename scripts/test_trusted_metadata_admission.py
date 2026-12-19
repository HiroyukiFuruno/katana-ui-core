from __future__ import annotations
import zipfile

import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch


ROOT = Path(__file__).resolve().parents[1]
PATH = ROOT / "scripts/release/trusted_metadata_admission.py"
SPEC = importlib.util.spec_from_file_location("trusted_metadata_admission", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class TrustedMetadataAdmissionTests(unittest.TestCase):
    def test_trusted_admission_is_read_only_and_automatic_for_release_candidates(self) -> None:
        workflow = (ROOT / ".github/workflows/metadata-attestation-admission.yml").read_text(encoding="utf-8")
        self.assertIn("pull_request_target:", workflow)
        self.assertIn("ready_for_review, labeled", workflow)
        self.assertIn("head.repo.full_name == github.repository", workflow)
        self.assertIn("startsWith(github.event.pull_request.head.ref, 'release/v')", workflow)
        preflight = (ROOT / ".github/workflows/release-preflight.yml").read_text(encoding="utf-8")
        self.assertIn("verify-admission", preflight)
        self.assertIn("sleep 10", preflight)
        self.assertIn("candidate=full", preflight)
        self.assertIn("contents: read", workflow)
        self.assertNotIn("contents: write", workflow)
        self.assertIn("ref: ${{ github.event.pull_request.base.sha }}", workflow)

    def test_attestation_download_streams_api_stdout_without_an_output_flag(self) -> None:
        bundle = MagicMock()
        bundle.namelist.return_value = ["metadata-attestation.json"]
        bundle.read.return_value = b'{"trusted": true}'
        artifacts = '{"artifacts": [{"id": 7, "name": "kuc-trusted-metadata-attestation", "expired": false}]}'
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
            self.assertEqual({"trusted": True}, MODULE.authoritative_attestation("owner/repo", "22"))
        download = command.call_args_list[1]
        self.assertEqual(
            ("gh", "api", "repos/owner/repo/actions/artifacts/7/zip"),
            download.args[0],
        )
        self.assertNotIn("--output", download.args[0])
        self.assertIn("stdout", download.kwargs)

    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-trusted-admission-")
        self.repo = Path(self.temp.name)
        subprocess.run(("git", "init", "-q", str(self.repo)), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.name", "test"), check=True)
        self.write_tree("0.7.1")
        self.base = self.commit("base")

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write(self, path: str, value: str) -> None:
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(value, encoding="utf-8")

    def write_tree(self, version: str) -> None:
        self.write(
            "Cargo.toml",
            "[workspace]\nmembers = []\n\n[workspace.package]\n"
            f'version = "{version}"\n\n[workspace.dependencies]\n'
            f'katana-ui-core = {{ version = "{version}", path = "crates/katana-ui-core" }}\n',
        )
        self.write(
            "Cargo.lock",
            "version = 4\n\n" + "\n\n".join(
                f'[[package]]\nname = "{name}"\nversion = "{version}"'
                for name in ("katana-ui-core", "katana-ui-core-native-ime-evidence", "katana-ui-core-storybook")
            ) + "\n",
        )
        self.write("src/lib.rs", "pub const VALUE: &str = \"base\";\n")
        self.write("scripts/release/validation_scope.py", "trusted base verifier\n")

    def commit(self, message: str) -> str:
        subprocess.run(("git", "-C", str(self.repo), "add", "-A"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "commit", "-qm", message), check=True)
        return subprocess.check_output(("git", "-C", str(self.repo), "rev-parse", "HEAD"), text=True).strip()

    def test_materialized_workspace_overlays_only_candidate_cargo_blobs(self) -> None:
        self.write_tree("0.7.2")
        self.write("src/lib.rs", "pub const VALUE: &str = \"candidate must not run\";\n")
        head = self.commit("candidate")
        with tempfile.TemporaryDirectory(prefix="kuc-materialized-") as directory:
            workspace = Path(directory)
            MODULE.materialize_candidate_metadata(self.repo, self.base, head, workspace)
            self.assertIn('version = "0.7.2"', (workspace / "Cargo.toml").read_text(encoding="utf-8"))
            self.assertEqual("pub const VALUE: &str = \"base\";\n", (workspace / "src/lib.rs").read_text(encoding="utf-8"))
            self.assertEqual("trusted base verifier\n", (workspace / "scripts/release/validation_scope.py").read_text(encoding="utf-8"))

    def test_mutated_candidate_validator_or_workflow_is_rejected_by_base_evidence(self) -> None:
        self.write_tree("0.7.2")
        self.write("scripts/release/validation_scope.py", "candidate mutation\n")
        self.write(".github/workflows/release-preflight.yml", "candidate mutation\n")
        head = self.commit("mutated candidate")
        spec = importlib.util.spec_from_file_location("metadata_evidence_mutation", ROOT / "scripts/release/metadata_evidence.py")
        assert spec is not None and spec.loader is not None
        evidence = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = evidence
        spec.loader.exec_module(evidence)
        failures = evidence.metadata_only_failures(self.repo, self.base, head)
        self.assertTrue(any("validation_scope.py" in failure for failure in failures))
        self.assertTrue(any("release-preflight.yml" in failure for failure in failures))

    def test_attestation_binds_pr_head_base_and_trusted_workflow(self) -> None:
        checks = [{"name": "cargo-metadata-locked", "exit_code": 0}]
        parent = MODULE.parent_full_gate_binding(
            {"run_id": "11", "source_sha": "a" * 40, "tested_sha": "d" * 40, "content_digest": "c" * 64, "expires_at": "2030-01-01T00:00:00Z"},
            {"id": 11, "head_sha": "a" * 40},
            "e" * 64,
        )
        value = MODULE.attestation(
            "owner/repo", 7, self.base, "b" * 40, "release/v0.7.2", self.base, "22", checks, "c" * 64, "c" * 64, parent,
        )
        self.assertEqual("owner/repo", value["repository"])
        self.assertEqual(self.base, value["trusted_workflow"]["source_sha"])
        self.assertEqual("b" * 40, value["pull_request"]["head_sha"])
        self.assertEqual(self.base, value["pull_request"]["base_sha"])
        self.assertEqual("a" * 40, value["parent_full_gate"]["source_sha"])

    def test_parent_full_gate_rejects_absent_or_invalid_proof(self) -> None:
        with self.assertRaisesRegex(ValueError, "missing"):
            MODULE.parent_full_gate_binding(None, None, "e" * 64)
        with self.assertRaisesRegex(ValueError, "invalid"):
            MODULE.parent_full_gate_binding(
                {"run_id": "11", "source_sha": "a" * 40, "content_digest": "not-a-digest"},
                {"id": 11, "head_sha": "a" * 40},
                "e" * 64,
            )

    def test_non_metadata_release_is_successful_without_attestation(self) -> None:
        self.write("src/lib.rs", "pub const VALUE: &str = \"full release\";\n")
        head = self.commit("full release")
        evidence_spec = importlib.util.spec_from_file_location("metadata_evidence_nonmetadata", ROOT / "scripts/release/metadata_evidence.py")
        assert evidence_spec is not None and evidence_spec.loader is not None
        evidence = importlib.util.module_from_spec(evidence_spec)
        evidence_spec.loader.exec_module(evidence)
        self.assertEqual(frozenset({"src/lib.rs"}), MODULE.changed_paths(evidence, self.repo, self.base, head))
        with tempfile.TemporaryDirectory(prefix="kuc-github-output-") as directory:
            output = Path(directory) / "output"
            MODULE.write_output(output, False, "non-metadata")
            self.assertEqual("metadata_applicable=false\nmetadata_reason=non-metadata\n", output.read_text(encoding="utf-8"))

    def test_pull_request_identity_rejects_fork_or_stale_head(self) -> None:
        value = {
            "number": 7,
            "base": {"ref": "master", "sha": self.base},
            "head": {"ref": "release/v0.7.2", "sha": "b" * 40, "repo": {"full_name": "owner/repo"}},
        }
        MODULE.pull_request_identity(value, "owner/repo", 7, self.base, "b" * 40, "release/v0.7.2")
        value["head"]["repo"] = {"full_name": "fork/repo"}
        with self.assertRaises(ValueError):
            MODULE.pull_request_identity(value, "owner/repo", 7, self.base, "b" * 40, "release/v0.7.2")

    def test_workflow_is_base_owned_and_never_checks_out_head(self) -> None:
        workflow = (ROOT / ".github/workflows/metadata-attestation-admission.yml").read_text(encoding="utf-8")
        self.assertIn("pull_request_target:", workflow)
        self.assertIn("actions: read", workflow)
        self.assertIn("contents: read", workflow)
        self.assertIn("pull-requests: read", workflow)
        self.assertIn("ref: ${{ github.event.pull_request.base.sha }}", workflow)
        self.assertNotIn("ref: ${{ github.event.pull_request.head.sha }}", workflow)
        self.assertIn("trusted_metadata_admission.py", workflow)
        self.assertIn("steps.admission.outputs.metadata_applicable == 'true'", workflow)


if __name__ == "__main__":
    unittest.main()
