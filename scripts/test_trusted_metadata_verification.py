from __future__ import annotations

import argparse
import importlib.util
import json
from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


ROOT = Path(__file__).resolve().parents[1]
PATH = ROOT / "scripts/release/trusted_metadata_admission.py"
SPEC = importlib.util.spec_from_file_location("trusted_metadata_verification", PATH)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class TrustedMetadataVerificationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="kuc-trusted-consumer-")
        self.repo = Path(self.temp.name)
        subprocess.run(("git", "init", "-q", str(self.repo)), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.email", "test@example.invalid"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "config", "user.name", "test"), check=True)
        (self.repo / "Cargo.toml").write_text("[workspace]\nmembers = []\n", encoding="utf-8")
        self.base = self.commit("base")
        (self.repo / "Cargo.lock").write_text("version = 4\n", encoding="utf-8")
        self.head = self.commit("candidate")
        tree = subprocess.check_output(("git", "-C", str(self.repo), "rev-parse", f"{self.head}^{{tree}}"), text=True).strip()
        self.merge = subprocess.check_output(("git", "-C", str(self.repo), "commit-tree", tree, "-p", self.base), input="squash\n", text=True).strip()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def commit(self, message: str) -> str:
        subprocess.run(("git", "-C", str(self.repo), "add", "-A"), check=True)
        subprocess.run(("git", "-C", str(self.repo), "commit", "-qm", message), check=True)
        return subprocess.check_output(("git", "-C", str(self.repo), "rev-parse", "HEAD"), text=True).strip()

    def test_publication_tree_accepts_exact_squash_tree(self) -> None:
        MODULE.require_publication_tree(self.repo, self.base, self.head, self.merge)

    def test_publication_tree_rejects_mutated_merge_tree(self) -> None:
        (self.repo / "Cargo.lock").write_text("version = 5\n", encoding="utf-8")
        mutated = self.commit("mutation")
        with self.assertRaises(ValueError):
            MODULE.require_publication_tree(self.repo, self.base, self.head, mutated)

    def test_trusted_run_rejects_forged_base_owned_workflow_identity(self) -> None:
        run = {
            "id": 11,
            "event": "pull_request_target",
            # WHY: run APIのhead fieldでcandidateを、artifactでbase実行revisionを束縛する。
            "head_sha": self.head,
            "head_branch": "release/v0.7.2",
            "path": MODULE.WORKFLOW_PATH,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
            "pull_requests": [],
        }
        MODULE.trusted_run_binding(run, "owner/repo", "11", "release/v0.7.2", self.head)
        with self.assertRaises(ValueError):
            MODULE.trusted_run_binding(run, "owner/repo", "12", "release/v0.7.2", self.head)
        with self.assertRaises(ValueError):
            MODULE.trusted_run_binding({**run, "event": "pull_request"}, "owner/repo", "11", "release/v0.7.2", self.head)
        with self.assertRaises(ValueError):
            MODULE.trusted_run_binding(run, "owner/repo", "11", "release/v0.7.3", self.head)
        with self.assertRaises(ValueError):
            MODULE.trusted_run_binding(run, "owner/repo", "11", "release/v0.7.2", self.base)
        run["path"] = ".github/workflows/forged.yml"
        with self.assertRaises(ValueError):
            MODULE.trusted_run_binding(run, "owner/repo", "11", "release/v0.7.2", self.head)

    def test_artifact_selection_rejects_missing_expired_and_duplicate_artifacts(self) -> None:
        values = (
            {"artifacts": []},
            {"artifacts": [{"name": MODULE.ARTIFACT_NAME, "id": 1, "expired": True}]},
            {"artifacts": [{"name": MODULE.ARTIFACT_NAME, "id": 1, "expired": False}, {"name": MODULE.ARTIFACT_NAME, "id": 2, "expired": False}]},
        )
        for value in values:
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    MODULE.unexpired_artifact_id(value, MODULE.ARTIFACT_NAME)

    def test_consumer_rejects_forged_artifact_and_expired_parent_binding(self) -> None:
        submitted = {"trusted_workflow": {"run_id": "11"}}
        with self.assertRaises(ValueError):
            MODULE.require_authoritative_attestation(submitted, {"trusted_workflow": {"run_id": "12"}})
        expired = {"expires_at": "2020-01-01T00:00:00Z"}
        with self.assertRaisesRegex(ValueError, "stale"):
            MODULE.require_current_parent_binding(expired, expired, datetime(2026, 1, 1, tzinfo=timezone.utc))

    def test_admission_reuses_authoritative_current_parent_binding(self) -> None:
        source = PATH.read_text(encoding="utf-8")
        self.assertIn("pipeline.parent_evidence(args.repo, args.repository, base_sha, str(parent_id))", source)
        self.assertIn("require_current_parent_binding(parent, expected_parent)", source)
        self.assertIn("parent[\"semantic_product_digest\"] != expected_parent[\"semantic_product_digest\"]", source)

    def test_verify_admission_accepts_current_artifact_and_rejects_forged_variants(self) -> None:
        digest = "d" * 64
        parent = {
            "run_id": "17",
            "source_sha": self.base,
            "tested_sha": self.base,
            "content_digest": digest,
            "expires_at": "2099-01-01T00:00:00Z",
            "semantic_product_digest": digest,
        }
        submitted = {
            "schema_version": 1,
            "kind": MODULE.ARTIFACT_KIND,
            "repository": "owner/repo",
            "trusted_workflow": {"path": MODULE.WORKFLOW_PATH, "source_sha": self.base, "run_id": "11"},
            "pull_request": {"number": 7, "base_sha": self.base, "head_sha": self.head, "head_ref": "release/v0.7.2", "head_repository": "owner/repo"},
            "parent_full_gate": parent,
            "semantic_product_digest": digest,
            "checks": [{"name": name, "exit_code": 0} for name in (
                "resolve-release-version", "metadata-scoped-validation", "cargo-metadata-locked",
                "cargo-package", "cargo-publish-dry-run",
            )],
        }
        run = {"id": 11, "event": "pull_request_target", "head_sha": self.head, "head_branch": "release/v0.7.2", "path": MODULE.WORKFLOW_PATH, "repository": {"full_name": "owner/repo"}, "status": "completed", "conclusion": "success"}
        parent_run = {"id": 17, "head_sha": self.base}
        pr = {"number": 7, "base": {"ref": "master", "sha": self.base}, "head": {"ref": "release/v0.7.2", "sha": self.head, "repo": {"full_name": "owner/repo"}}}
        pipeline = type("Pipeline", (), {
            "parent_evidence": staticmethod(lambda *_: (parent, parent_run)),
            "semantic_digest": staticmethod(lambda *_: digest),
        })
        args = argparse.Namespace(repo=self.repo, repository="owner/repo", pr_number=7, base_sha=self.base, head_sha=self.head, head_ref="release/v0.7.2", run_id="11", attestation=self.repo / "attestation.json")
        args.attestation.write_text(json.dumps(submitted), encoding="utf-8")
        with patch.object(MODULE, "api_run", side_effect=(run, parent_run)), patch.object(MODULE, "pull_request", return_value=pr), patch.object(MODULE, "load_module", return_value=pipeline):
            self.assertEqual(0, MODULE.verify_admission(args))
            for mutation in (
                {"parent_full_gate": {**parent, "expires_at": "2020-01-01T00:00:00Z"}},
                {"parent_full_gate": {**parent, "content_digest": "e" * 64}},
                {"semantic_product_digest": "e" * 64},
                {"trusted_workflow": {**submitted["trusted_workflow"], "run_id": "12"}},
                {"pull_request": {**submitted["pull_request"], "number": 8}},
            ):
                invalid = {**submitted, **mutation}
                args.attestation.write_text(json.dumps(invalid), encoding="utf-8")
                with self.assertRaises(ValueError):
                    MODULE.verify_admission(args)

    def test_publication_binds_the_base_owned_run_and_pr_artifact_independently(self) -> None:
        subprocess.run(("git", "-C", str(self.repo), "switch", "--detach", "-q", self.merge), check=True)
        digest = "d" * 64
        parent = {
            "run_id": "17",
            "source_sha": self.base,
            "tested_sha": self.base,
            "content_digest": digest,
            "expires_at": "2099-01-01T00:00:00Z",
            "semantic_product_digest": digest,
        }
        submitted = {
            "schema_version": 1,
            "kind": MODULE.ARTIFACT_KIND,
            "repository": "owner/repo",
            "trusted_workflow": {"path": MODULE.WORKFLOW_PATH, "source_sha": self.base, "run_id": "11"},
            "pull_request": {
                "number": 7,
                "base_sha": self.base,
                "head_sha": self.head,
                "head_ref": "release/v0.7.2",
                "head_repository": "owner/repo",
            },
            "parent_full_gate": parent,
            "semantic_product_digest": digest,
            "checks": [
                {"name": name, "exit_code": 0}
                for name in (
                    "resolve-release-version", "metadata-scoped-validation", "cargo-metadata-locked",
                    "cargo-package", "cargo-publish-dry-run",
                )
            ],
        }
        run = {
            "id": 11,
            "event": "pull_request_target",
            "head_sha": self.head,
            "head_branch": "release/v0.7.2",
            "path": MODULE.WORKFLOW_PATH,
            "repository": {"full_name": "owner/repo"},
            "status": "completed",
            "conclusion": "success",
        }
        pr = {
            "number": 7,
            "merged": True,
            "merge_commit_sha": self.merge,
            "base": {"ref": "master"},
            "head": {"ref": "release/v0.7.2", "sha": self.head, "repo": {"full_name": "owner/repo"}},
        }
        pipeline = type("Pipeline", (), {
            "parent_evidence": staticmethod(lambda *_: (parent, {"id": 17, "head_sha": self.base})),
            "semantic_digest": staticmethod(lambda *_: digest),
        })
        args = argparse.Namespace(
            repo=self.repo, repository="owner/repo", pr_number=7, base_sha=self.base,
            head_sha=self.head, merge_sha=self.merge, attestation=self.repo / "attestation.json",
        )
        args.attestation.write_text(json.dumps(submitted), encoding="utf-8")
        with (
            patch.object(MODULE, "authoritative_attestation", return_value=submitted),
            patch.object(MODULE, "api_run", side_effect=(run, {"id": 17, "head_sha": self.base})),
            patch.object(MODULE, "pull_request", return_value=pr),
            patch.object(MODULE, "load_module", return_value=pipeline),
            patch.object(MODULE, "trusted_run_binding", wraps=MODULE.trusted_run_binding) as binding,
        ):
            self.assertEqual(0, MODULE.verify_publication(args))
        binding.assert_called_once_with(run, "owner/repo", "11", "release/v0.7.2", self.head)
        invalid_revision = {
            **submitted,
            "trusted_workflow": {**submitted["trusted_workflow"], "source_sha": self.head},
        }
        args.attestation.write_text(json.dumps(invalid_revision), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "identity is invalid"):
            MODULE.verify_publication(args)


if __name__ == "__main__":
    unittest.main()
