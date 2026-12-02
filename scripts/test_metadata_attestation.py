#!/usr/bin/env python3
from __future__ import annotations

import importlib.util
import sys
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path


PATH = Path(__file__).parent / "release/metadata_attestation.py"
SPEC = importlib.util.spec_from_file_location("metadata_attestation", PATH)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)

NOW = datetime(2026, 11, 29, tzinfo=timezone.utc)
REPOSITORY = "owner/repo"
PARENT_SHA = "a" * 40
CURRENT_SHA = "b" * 40
PARENT_DIGEST = "c" * 64
CURRENT_DIGEST = "c" * 64


def parent_evidence(**overrides: object) -> dict[str, object]:
    value: dict[str, object] = {
        "schema_version": 4,
        "issuer": "github-actions",
        "workflow": ".github/workflows/release-preflight.yml",
        "repository": REPOSITORY,
        "run_id": "11",
        "source_sha": PARENT_SHA,
        "tested_sha": "d" * 40,
        "content_digest": "full-tree-digest",
        "environment": {"runner": "ubuntu"},
        "result": "passed",
        "expires_at": (NOW + timedelta(hours=1)).isoformat(),
    }
    value.update(overrides)
    return value


def parent_run(**overrides: object) -> dict[str, object]:
    value: dict[str, object] = {
        "id": 11,
        "event": "pull_request",
        "head_branch": "release/v0.7.1",
        "status": "completed",
        "conclusion": "success",
        "repository": {"full_name": REPOSITORY},
        "head_sha": PARENT_SHA,
        "path": ".github/workflows/release-preflight.yml",
    }
    value.update(overrides)
    return value


def current_run(**overrides: object) -> dict[str, object]:
    value: dict[str, object] = {
        "id": 22,
        "event": "pull_request",
        "head_branch": "release/v0.7.2",
        "status": "completed",
        "conclusion": "success",
        "repository": {"full_name": REPOSITORY},
        "head_sha": CURRENT_SHA,
        "path": ".github/workflows/release-preflight.yml",
    }
    value.update(overrides)
    return value


def checks() -> list[dict[str, object]]:
    return [{"name": name, "exit_code": 0} for name in MODULE.REQUIRED_CHECKS]


class MetadataAttestationTests(unittest.TestCase):
    def attestation(self) -> dict[str, object]:
        return MODULE.build_attestation(
            parent_evidence(), PARENT_DIGEST, CURRENT_SHA, "22", CURRENT_DIGEST, "v0.7.2", checks(),
        )

    def failures(
        self, attestation: object | None = None, evidence: object | None = None,
        old_run: object | None = None, new_run: object | None = None, digest: str = CURRENT_DIGEST,
        parent_digest: str = PARENT_DIGEST,
    ) -> list[str]:
        return MODULE.verify_attestation(
            self.attestation() if attestation is None else attestation,
            parent_evidence() if evidence is None else evidence,
            parent_run() if old_run is None else old_run,
            "full-tree-digest", PARENT_SHA, parent_digest,
            current_run() if new_run is None else new_run,
            REPOSITORY, digest, NOW,
        )

    def test_accepts_verified_parent_and_current_release_head(self) -> None:
        self.assertEqual([], self.failures())

    def test_rejects_parent_tampering_and_expiration(self) -> None:
        self.assertTrue(self.failures(evidence=parent_evidence(source_sha="e" * 40)))
        self.assertTrue(self.failures(evidence=parent_evidence(expires_at=NOW.isoformat())))
        self.assertTrue(self.failures(old_run=parent_run(conclusion="failure")))

    def test_rejects_current_run_tampering(self) -> None:
        for run in (
            current_run(id=23), current_run(head_sha="f" * 40), current_run(head_branch="release/v0.7.3"),
            current_run(path=".github/workflows/other.yml"), current_run(conclusion="failure"),
        ):
            with self.subTest(run=run):
                self.assertTrue(self.failures(new_run=run))

    def test_rejects_digest_and_check_tampering(self) -> None:
        attestation = self.attestation()
        current = attestation["current"]
        assert isinstance(current, dict)
        current["semantic_product_digest"] = "d" * 64
        self.assertTrue(self.failures(attestation=attestation))
        attestation = self.attestation()
        current = attestation["current"]
        assert isinstance(current, dict) and isinstance(current["checks"], list)
        current["checks"][0]["exit_code"] = 1
        self.assertTrue(self.failures(attestation=attestation))
        self.assertTrue(self.failures(parent_digest="e" * 64))

    def test_builder_rejects_unknown_or_failed_checks(self) -> None:
        bad = checks()
        bad[-1] = {"name": "unknown", "exit_code": 0}
        with self.assertRaises(ValueError):
            MODULE.build_attestation(parent_evidence(), PARENT_DIGEST, CURRENT_SHA, "22", CURRENT_DIGEST, "v0.7.2", bad)
        with self.assertRaises(ValueError):
            MODULE.build_attestation(parent_evidence(), PARENT_DIGEST, CURRENT_SHA, "22", "e" * 64, "v0.7.2", checks())


if __name__ == "__main__":
    unittest.main()
