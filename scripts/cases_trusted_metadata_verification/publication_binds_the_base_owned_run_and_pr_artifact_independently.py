from __future__ import annotations
import argparse
import json
import subprocess
from unittest.mock import patch
from .context import MODULE


class PublicationBindsTheBaseOwnedRunAndPrArtifactIndependentlyMethods:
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
            patch("trusted_metadata_admission_publication_pull_request_identity.authoritative_attestation", return_value=submitted),
            patch("trusted_metadata_admission_publication_pull_request_identity.api_run", side_effect=(run, {"id": 17, "head_sha": self.base})),
            patch("trusted_metadata_admission_publication_pull_request_identity.pull_request", return_value=pr),
            patch("trusted_metadata_admission_publication_pull_request_identity.load_module", return_value=pipeline),
            patch("trusted_metadata_admission_publication_pull_request_identity.trusted_run_binding", wraps=MODULE.trusted_run_binding) as binding,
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
