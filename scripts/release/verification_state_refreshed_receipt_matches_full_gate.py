from __future__ import annotations
import hashlib
from pathlib import Path
from verification_state_context import (
    CONFIGURATION_PIPELINE,
    DOCUMENTATION_PIPELINE,
    MANIFEST_EXCLUDED_PATHS,
    SCHEMA_VERSION,
    SCOPED_NON_PRODUCT_TESTS,
)
from verification_state_context_digest import (
    command_output,
    configuration_results_passed,
    documentation_results_passed,
    receipt_environment_matches_context,
    scoped_results_passed,
)
from verification_state_valid_manifest import (
    configuration_digest_from_manifest,
    documentation_digest_from_manifest,
    documentation_path,
    product_digest_from_manifest,
    refreshable_configuration_path,
    scoped_product_digest_from_manifest,
    scoped_targets,
    valid_manifest,
)


def refreshed_receipt_matches_full_gate(payload: dict[str, object], manifest: dict[str, str]) -> bool:
    mode = payload.get("verification_mode")
    base = bool(
        payload.get("schema_version") == SCHEMA_VERSION
        and payload.get("configuration_digest") == configuration_digest_from_manifest(manifest)
        and payload.get("documentation_digest") == documentation_digest_from_manifest(manifest)
        and receipt_environment_matches_context(payload)
        and payload.get("tracked_input_manifest") == manifest
        and documentation_results_passed(payload.get("documentation_results"))
    )
    if mode == "full" or mode == "documentation":
        return base and payload.get("product_digest") == product_digest_from_manifest(manifest)
    if mode == "configuration":
        return bool(base and payload.get("product_digest") == product_digest_from_manifest(manifest)
            and payload.get("configuration_targets") == [name for name, _ in CONFIGURATION_PIPELINE]
            and configuration_results_passed(payload.get("configuration_results")))
    if mode != "scoped-non-product":
        return False
    changed = payload.get("scoped_changed_paths")
    targets = payload.get("scoped_targets")
    expected = tuple(dict.fromkeys(test for path in changed for test in SCOPED_NON_PRODUCT_TESTS[path])) if isinstance(changed, list) and all(isinstance(path, str) and path in SCOPED_NON_PRODUCT_TESTS for path in changed) else ()
    configuration_ok = "configuration_results" not in payload or (
        payload.get("configuration_targets") == [name for name, _ in CONFIGURATION_PIPELINE]
        and configuration_results_passed(payload.get("configuration_results"))
    )
    return bool(base and configuration_ok and changed and targets == list(expected)
        and payload.get("product_digest") == scoped_product_digest_from_manifest(manifest)
        and payload.get("product_evidence_digest") == payload.get("product_digest")
        and isinstance(payload.get("product_evidence_head_sha"), str) and len(payload["product_evidence_head_sha"]) == 40
        and scoped_results_passed(payload.get("scoped_results"), expected))


def publication_admitted(payload: dict[str, object], manifest: dict[str, str], pr_ci_success: bool) -> bool:
    """Post-merge admission performs no configuration command execution."""
    return pr_ci_success and refreshed_receipt_matches_full_gate(payload, manifest)


def workflow_source_audit_fingerprint(repo: Path) -> str:
    """Fingerprint every input that refresh does not execute again."""
    digest = hashlib.sha256()
    tracked = command_output(repo, "git", "ls-files", "-s", "-z").split("\0")
    sources: list[tuple[str, str]] = []
    for entry in tracked:
        if not entry:
            continue
        metadata, separator, path = entry.partition("\t")
        fields = metadata.split()
        if not separator or len(fields) != 3:
            raise ValueError("Git index entry is malformed")
        if path == "scripts/release/verification_state.py" or path in MANIFEST_EXCLUDED_PATHS or documentation_path(path):
            continue
        if refreshable_configuration_path(path):
            continue
        sources.append((path, fields[1]))
    for path, blob_sha in sorted(sources):
        digest.update(path.encode("utf-8"))
        digest.update(b"\0")
        digest.update(blob_sha.encode("utf-8"))
        digest.update(b"\0")
    return digest.hexdigest()


def manifest_reuse_mode(previous: object, current: object) -> str:
    """Recognize only an exact tree or workflow-YAML-only delta."""
    if not valid_manifest(previous) or not valid_manifest(current):
        return "full"
    assert isinstance(previous, dict) and isinstance(current, dict)
    changed = [
        path for path in sorted(set(previous) | set(current))
        if previous.get(path) != current.get(path)
    ]
    if not changed:
        return "exact"
    if all(documentation_path(path) for path in changed):
        return "documentation"
    if any(path not in previous or path not in current for path in changed):
        return "scoped-non-product" if scoped_targets(previous, current) is not None else "full"
    if all(refreshable_configuration_path(path) for path in changed):
        return "configuration"
    return "scoped-non-product" if scoped_targets(previous, current) is not None else "full"


def validate_refresh_inputs(
    payload: dict[str, object],
    current_manifest: dict[str, str],
    current_environment: str, expected_mode: str = "configuration",
) -> None:
    if payload.get("schema_version") != SCHEMA_VERSION:
        raise ValueError("receipt schema is not refreshable")
    previous = payload.get("tracked_input_manifest")
    if manifest_reuse_mode(previous, current_manifest) != expected_mode:
        raise ValueError(f"receipt refresh requires {expected_mode}-only tracked changes")
    digest = scoped_product_digest_from_manifest if payload.get("verification_mode") == "scoped-non-product" else product_digest_from_manifest
    if not isinstance(previous, dict) or payload.get("product_digest") != digest(current_manifest):
        raise ValueError("full product evidence does not match current inputs")
    if not receipt_environment_matches_context(payload):
        raise ValueError("full product evidence environment is malformed")
    if payload.get("environment_digest") != current_environment:
        raise ValueError("full product evidence environment does not match")


def refresh_workflow_receipt(
    payload: dict[str, object],
    current_manifest: dict[str, str],
    current_environment: str,
    configuration_results: list[dict[str, object]],
) -> dict[str, object]:
    """Bind an unchanged product proof to a fully checked current workflow."""
    validate_refresh_inputs(payload, current_manifest, current_environment)
    if not configuration_results_passed(configuration_results):
        raise ValueError("workflow configuration checks failed")
    return {
        **payload,
        "schema_version": SCHEMA_VERSION,
        "tracked_input_manifest": current_manifest,
        "configuration_digest": configuration_digest_from_manifest(current_manifest),
        "verification_mode": "scoped-non-product" if payload.get("verification_mode") == "scoped-non-product" else "configuration",
        "configuration_targets": [name for name, _ in CONFIGURATION_PIPELINE],
        "configuration_results": configuration_results,
    }


def refresh_documentation_receipt(
    payload: dict[str, object], current_manifest: dict[str, str], current_environment: str,
    documentation_results: list[dict[str, object]],
) -> dict[str, object]:
    validate_refresh_inputs(payload, current_manifest, current_environment, "documentation")
    if not documentation_results_passed(documentation_results):
        raise ValueError("documentation checks failed")
    return {
        **payload,
        "schema_version": SCHEMA_VERSION,
        "tracked_input_manifest": current_manifest,
        "documentation_digest": documentation_digest_from_manifest(current_manifest),
        "documentation_targets": [name for name, _ in DOCUMENTATION_PIPELINE],
        "documentation_results": documentation_results,
    }
