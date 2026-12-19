from __future__ import annotations
import hashlib
from verification_state_context import (
    APPROVED_PIPELINE,
    REUSABLE_WORKFLOW_PATHS,
    REVIEWED_JUSTFILE_PAIR,
    RULE_ONLY_PATHS,
    SCHEMA_VERSION,
    SCOPED_NON_PRODUCT_TESTS,
)
from verification_state_context_digest import receipt_environment_matches_context, scoped_results_passed


def valid_manifest(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(path, str)
        and isinstance(digest, str)
        and len(digest) == 64
        and all(character in "0123456789abcdef" for character in digest)
        for path, digest in value.items()
    )


def scoped_targets(previous: object, current: object) -> tuple[tuple[str, ...], tuple[str, ...]] | None:
    if not valid_manifest(previous) or not valid_manifest(current):
        return None
    assert isinstance(previous, dict) and isinstance(current, dict)
    changed = tuple(sorted(path for path in set(previous) | set(current) if previous.get(path) != current.get(path)))
    if not changed or any(path not in current or path not in SCOPED_NON_PRODUCT_TESTS for path in changed):
        return None
    if "Justfile" in changed:
        if (previous.get("Justfile"), current.get("Justfile")) != REVIEWED_JUSTFILE_PAIR:
            return None
    if "scripts/assert-kuc-release-readiness.py" in changed:
        if (previous.get("scripts/assert-kuc-release-readiness.py"), current.get("scripts/assert-kuc-release-readiness.py")) != (
            "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5",
            "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac",
        ):
            return None
    return changed, tuple(dict.fromkeys(test for path in changed for test in SCOPED_NON_PRODUCT_TESTS[path]))


def workflow_path(path: str) -> bool:
    return path in REUSABLE_WORKFLOW_PATHS


def refreshable_configuration_path(path: str) -> bool:
    """Only reviewed workflow data may reuse unchanged product verification."""
    return workflow_path(path)


def configuration_digest_from_manifest(manifest: dict[str, str]) -> str:
    digest = hashlib.sha256()
    for path in sorted(path for path in manifest if refreshable_configuration_path(path)):
        digest.update(path.encode())
        digest.update(b"\0")
        digest.update(manifest[path].encode())
        digest.update(b"\0")
    return digest.hexdigest()


def documentation_path(path: str) -> bool:
    """文書・作業規約だけの再検査は明示した追跡対象に限定する。"""
    return path.startswith("docs/") or path in RULE_ONLY_PATHS


def product_digest_from_manifest(manifest: dict[str, str]) -> str:
    digest = hashlib.sha256()
    for path in sorted(manifest):
        if refreshable_configuration_path(path) or documentation_path(path):
            continue
        digest.update(path.encode())
        digest.update(b"\0")
        digest.update(manifest[path].encode())
        digest.update(b"\0")
    return digest.hexdigest()


def scoped_product_digest_from_manifest(manifest: dict[str, str]) -> str:
    digest = hashlib.sha256()
    for path in sorted(manifest):
        if refreshable_configuration_path(path) or documentation_path(path) or path in SCOPED_NON_PRODUCT_TESTS:
            continue
        digest.update(path.encode())
        digest.update(b"\0")
        digest.update(manifest[path].encode())
        digest.update(b"\0")
    return digest.hexdigest()


def documentation_digest_from_manifest(manifest: dict[str, str]) -> str:
    digest = hashlib.sha256()
    for path in sorted(path for path in manifest if documentation_path(path)):
        digest.update(path.encode())
        digest.update(b"\0")
        digest.update(manifest[path].encode())
        digest.update(b"\0")
    return digest.hexdigest()


def refresh_scoped_receipt(
    payload: dict[str, object], current: dict[str, str], environment: str,
    current_head: str, audit_fingerprint: str, results: list[dict[str, object]],
) -> dict[str, object]:
    previous = payload.get("tracked_input_manifest")
    target = scoped_targets(previous, current)
    pipeline = payload.get("pipeline")
    if (
        payload.get("schema_version") != SCHEMA_VERSION or payload.get("verification_mode") != "full"
        or target is None or not isinstance(previous, dict)
        or payload.get("product_digest") != product_digest_from_manifest(previous)
        or not receipt_environment_matches_context(payload) or payload.get("environment_digest") != environment
        or not isinstance(payload.get("actual_head_sha"), str) or len(str(payload["actual_head_sha"])) != 40
        or not isinstance(pipeline, list) or len(pipeline) != 1 or not isinstance(pipeline[0], dict)
        or pipeline[0].get("name") != APPROVED_PIPELINE[0]
        or pipeline[0].get("command") != list(APPROVED_PIPELINE[1]) or pipeline[0].get("exit_code") != 0
        or not scoped_results_passed(results, target[1])
        or scoped_product_digest_from_manifest(previous) != scoped_product_digest_from_manifest(current)
    ):
        raise ValueError("scoped receipt refresh requires unchanged product evidence and exact local checks")
    return {
        **payload, "actual_head_sha": current_head, "tracked_input_manifest": current,
        "product_digest": scoped_product_digest_from_manifest(current),
        "configuration_digest": configuration_digest_from_manifest(current),
        "documentation_digest": documentation_digest_from_manifest(current),
        "verification_mode": "scoped-non-product", "product_evidence_head_sha": payload["actual_head_sha"],
        "product_evidence_digest": scoped_product_digest_from_manifest(previous),
        "workflow_source_audit_fingerprint": audit_fingerprint,
        "scoped_changed_paths": list(target[0]), "scoped_targets": list(target[1]), "scoped_results": results,
    }
