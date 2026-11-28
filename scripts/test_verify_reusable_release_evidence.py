#!/usr/bin/env python3
from __future__ import annotations
import importlib.util
import sys
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

MODULE_PATH = Path(__file__).parent / "release" / "verify-reusable-release-evidence.py"
SPEC = importlib.util.spec_from_file_location("verify_reusable_release_evidence", MODULE_PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)
NOW = datetime(2026, 9, 20, tzinfo=timezone.utc)
REPO = "owner/repo"
HEAD = "a" * 40

def candidate(**overrides: object) -> dict[str, object]:
    value: dict[str, object] = {"schema_version": 4, "issuer": "github-actions", "workflow": ".github/workflows/release-preflight.yml", "repository": REPO, "run_id": "123", "source_sha": HEAD, "tested_sha": "b" * 40, "content_digest": "synthetic-merge-tree", "environment": {"recorded": "ubuntu"}, "result": "passed", "expires_at": (NOW + timedelta(hours=1)).isoformat()}
    value.update(overrides)
    return value

def source_run(**overrides: object) -> dict[str, object]:
    value: dict[str, object] = {"id": 123, "event": "pull_request", "head_branch": "release/v0.7.0", "status": "completed", "conclusion": "success", "repository": {"full_name": REPO}, "head_sha": HEAD, "path": ".github/workflows/release-preflight.yml"}
    value.update(overrides)
    return value

class ReusableEvidenceTest(unittest.TestCase):
    def failures(self, evidence: object = None, run: object = None, digest: str = "synthetic-merge-tree", head: str = HEAD) -> list[str]:
        return MODULE.reuse_failures(candidate() if evidence is None else evidence, source_run() if run is None else run, digest, REPO, head, NOW)

    def test_accepts_same_pr_run_head_and_synthetic_tree(self) -> None:
        self.assertEqual([], self.failures())

    def test_rejects_publication_tree_mismatch(self) -> None:
        self.assertTrue(self.failures(digest="master-tree-differs"))

    def test_rejects_another_pr_head(self) -> None:
        self.assertTrue(self.failures(head="c" * 40))
        self.assertTrue(self.failures(run=source_run(head_sha="c" * 40)))

    def test_rejects_run_identity_drift(self) -> None:
        for run in (source_run(id=456), source_run(event="workflow_dispatch"), source_run(head_branch="feature/x"), source_run(repository={"full_name": "attacker/repo"}), source_run(path=".github/workflows/other.yml"), source_run(status="in_progress"), source_run(conclusion="failure")):
            with self.subTest(run=run):
                self.assertTrue(self.failures(run=run))

    def test_rejects_expired_or_incomplete_evidence(self) -> None:
        self.assertTrue(self.failures(evidence=candidate(expires_at=NOW.isoformat())))
        self.assertTrue(self.failures(evidence=candidate(tested_sha="")))
        self.assertTrue(self.failures(evidence=candidate(issuer="local")))

    def test_environment_is_recorded_by_pr_evidence_not_rebuilt_post_merge(self) -> None:
        self.assertEqual([], self.failures(evidence=candidate(environment={"recorded": "different-pr-run"})))

if __name__ == "__main__":
    unittest.main()
