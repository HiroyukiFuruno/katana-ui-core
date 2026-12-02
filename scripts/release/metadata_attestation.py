#!/usr/bin/env python3
"""Bind a metadata-only release candidate to verified full product evidence."""

from __future__ import annotations

from datetime import datetime, timezone
import importlib.util
from pathlib import Path
import re
import sys
from typing import Any


SCHEMA_VERSION = 5
KIND = "release-metadata-attestation"
PARENT_WORKFLOW = ".github/workflows/release-preflight.yml"
CURRENT_WORKFLOW = ".github/workflows/release-preflight.yml"
REQUIRED_CHECKS = (
    "resolve-release-version",
    "release-target-check",
    "cargo-metadata-locked",
    "metadata-scoped-validation",
    "cargo-package",
    "cargo-publish-dry-run",
)
SHA = re.compile(r"^[0-9a-f]{40,64}$")
DIGEST = re.compile(r"^[0-9a-f]{64}$")
VERSION = re.compile(r"^v?(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")


def reusable_evidence_module() -> Any:
    path = Path(__file__).with_name("verify-reusable-release-evidence.py")
    spec = importlib.util.spec_from_file_location("kuc_reusable_release_evidence", path)
    if spec is None or spec.loader is None:
        raise ValueError("reusable release evidence verifier is unavailable")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def version_tag(value: object) -> str | None:
    if not isinstance(value, str):
        return None
    match = VERSION.fullmatch(value)
    return f"v{match.group(1)}.{match.group(2)}.{match.group(3)}" if match else None


def valid_sha(value: object) -> bool:
    return isinstance(value, str) and SHA.fullmatch(value) is not None


def valid_digest(value: object) -> bool:
    return isinstance(value, str) and DIGEST.fullmatch(value) is not None


def successful_checks(value: object) -> bool:
    if not isinstance(value, list) or len(value) != len(REQUIRED_CHECKS):
        return False
    return all(
        isinstance(check, dict)
        and check == {"name": name, "exit_code": 0}
        for check, name in zip(value, REQUIRED_CHECKS, strict=True)
    )


def parent_reference(evidence: dict[str, object], semantic_digest: str) -> dict[str, object]:
    return {
        "run_id": evidence.get("run_id"),
        "source_sha": evidence.get("source_sha"),
        "tested_sha": evidence.get("tested_sha"),
        "content_digest": evidence.get("content_digest"),
        "expires_at": evidence.get("expires_at"),
        "semantic_product_digest": semantic_digest,
    }


def build_attestation(
    parent_evidence: dict[str, object],
    parent_semantic_digest: str,
    current_source_sha: str,
    current_run_id: str,
    current_semantic_digest: str,
    candidate_version: str,
    checks: list[dict[str, object]],
) -> dict[str, object]:
    """Create an artifact whose current run is verified later through GitHub API."""
    tag = version_tag(candidate_version)
    if (
        not valid_digest(parent_semantic_digest)
        or not valid_sha(current_source_sha)
        or not current_run_id
        or not valid_digest(current_semantic_digest)
        or tag is None
        or not successful_checks(checks)
        or parent_semantic_digest != current_semantic_digest
    ):
        raise ValueError("metadata attestation inputs are invalid")
    return {
        "schema_version": SCHEMA_VERSION,
        "kind": KIND,
        "repository": parent_evidence.get("repository"),
        "parent": parent_reference(parent_evidence, parent_semantic_digest),
        "current": {
            "source_sha": current_source_sha,
            "run_id": current_run_id,
            "semantic_product_digest": current_semantic_digest,
            "candidate_version": tag,
            "checks": checks,
        },
    }


def current_run_failures(
    run: object, repository: str, source_sha: object, run_id: object, candidate_version: object,
) -> list[str]:
    tag = version_tag(candidate_version)
    failures: list[str] = []
    if not isinstance(run, dict):
        return ["current source run is missing"]
    if str(run.get("id")) != str(run_id):
        failures.append("current source run id does not match attestation")
    if run.get("event") != "pull_request" or run.get("head_sha") != source_sha:
        failures.append("current source run does not match attested PR head")
    run_repository = run.get("repository")
    if not isinstance(run_repository, dict) or run_repository.get("full_name") != repository:
        failures.append("current source run repository is untrusted")
    if run.get("path") != CURRENT_WORKFLOW:
        failures.append("current source workflow is untrusted")
    if run.get("status") != "completed" or run.get("conclusion") != "success":
        failures.append("current source run did not succeed")
    if tag is None or run.get("head_branch") != f"release/{tag}":
        failures.append("current source run branch does not match candidate version")
    return failures


def verify_attestation(
    attestation: object,
    parent_evidence: object,
    parent_source_run: object,
    parent_content_digest: str,
    parent_source_sha: str,
    parent_semantic_digest: str,
    current_source_run: object,
    repository: str,
    current_semantic_digest: str,
    now: datetime | None = None,
) -> list[str]:
    """Reject any evidence whose parent or current PR binding is incomplete."""
    if now is None:
        now = datetime.now(timezone.utc)
    if not isinstance(attestation, dict):
        return ["metadata attestation root must be an object"]
    failures: list[str] = []
    if attestation.get("schema_version") != SCHEMA_VERSION or attestation.get("kind") != KIND:
        failures.append("metadata attestation schema is unsupported")
    if attestation.get("repository") != repository:
        failures.append("metadata attestation repository is untrusted")
    parent = attestation.get("parent")
    current = attestation.get("current")
    if not isinstance(parent, dict) or not isinstance(current, dict):
        return failures + ["metadata attestation sections are malformed"]
    if not isinstance(parent_evidence, dict):
        return failures + ["parent release evidence is missing"]
    try:
        verifier = reusable_evidence_module()
        failures.extend(
            verifier.reuse_failures(
                parent_evidence, parent_source_run, parent_content_digest, repository, parent_source_sha, now,
            )
        )
    except (OSError, ValueError, ImportError, AttributeError):
        failures.append("parent release evidence verifier is unavailable")
    expected_parent = parent_reference(parent_evidence, parent.get("semantic_product_digest"))
    if parent != expected_parent:
        failures.append("parent release evidence does not match attestation")
    if not valid_digest(parent.get("semantic_product_digest")):
        failures.append("parent semantic product digest is invalid")
    if parent.get("semantic_product_digest") != parent_semantic_digest:
        failures.append("parent product digest does not match verified input")
    if not valid_sha(current.get("source_sha")) or not valid_digest(current.get("semantic_product_digest")):
        failures.append("current source identity is invalid")
    if current.get("semantic_product_digest") != parent_semantic_digest:
        failures.append("parent and current product digests differ")
    if current.get("semantic_product_digest") != current_semantic_digest:
        failures.append("current product digest does not match verified input")
    if not successful_checks(current.get("checks")):
        failures.append("metadata candidate checks did not all pass")
    failures.extend(
        current_run_failures(
            current_source_run, repository, current.get("source_sha"), current.get("run_id"), current.get("candidate_version"),
        )
    )
    return failures
