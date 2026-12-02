from __future__ import annotations

import importlib.util
from datetime import datetime, timezone
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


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

    def test_trusted_run_rejects_forged_workflow_or_pr_binding(self) -> None:
        run = {
            "id": 11,
            "event": "pull_request_target",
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


if __name__ == "__main__":
    unittest.main()
