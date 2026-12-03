#!/usr/bin/env python3
"""検査・レビュー・Git状態を対象ソースへ結び付け、古い成功による工程進行を防ぐ。"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from typing import Any, Iterable


SCHEMA_VERSION = 4
REVIEWED_JUSTFILE_PAIR = (
    "37d6a9e81826a7578a14f424a9a2b110827661113081f8f557cec5a07bb975e4",
    "d67fd67676c9e843d8cedaacd5d22e19879650b13426d61660585028b0b50129",
)
RECEIPT_RELATIVE = Path("ci/local-verification.json")
TRUSTED_BOT = "chatgpt-codex-connector[bot]"
APPROVED_PIPELINE = ("local-verification-pipeline", ("rtk", "proxy", "just", "local-verification-pipeline"))
EXCLUDED_DIGEST_PATHS = frozenset({"ci/local-verification.json"})
EXCLUDED_DIGEST_PREFIXES = ("docs/", "tmp/")
MANIFEST_EXCLUDED_PATHS = frozenset({"ci/local-verification.json"})
METADATA_ONLY_PATHS = frozenset({"Cargo.toml", "Cargo.lock"})
RULE_ONLY_PATHS = frozenset({"AGENTS.md"})
REUSABLE_WORKFLOW_PATHS = frozenset({
    ".github/workflows/native-ime-contract.yml",
    ".github/workflows/release-preflight.yml",
    ".github/workflows/release-publish-retry.yml",
    ".github/workflows/release.yml",
    ".github/workflows/test-and-build.yml",
})
SCOPED_NON_PRODUCT_TESTS = {
    "Justfile": ("scripts/test_hook_policy.py", "scripts/test_kuc_guardrails.py", "scripts/test_release_validation_scope.py"),
    "scripts/assert-strict-coverage-lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/test_assert_strict_coverage_lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/run-strict-coverage.sh": ("scripts/test_strict_coverage_measure.py", "scripts/test_coverage_xvfb.py"),
    "scripts/release/metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py",),
    "scripts/test_trusted_metadata_verification.py": ("scripts/test_trusted_metadata_verification.py",),
    ".githooks/pre-commit": ("scripts/test_hook_policy.py",),
    ".githooks/pre-push": ("scripts/test_hook_policy.py",),
    "scripts/hooks/pre_commit_scope.py": ("scripts/test_hook_policy.py",),
    ".github/workflows/native-ime-contract.yml": ("scripts/test_native_ime_contract_ci.py",),
    ".github/workflows/coverage-performance-probe.yml": ("scripts/test_strict_coverage_measure.py",),
    ".github/workflows/metadata-attestation-admission.yml": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    ".github/workflows/release-preflight.yml": ("scripts/test_coverage_ci_storage.py",),
    ".github/workflows/test-and-build.yml": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/release/check-scoped-validation.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/release/ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/test_ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/release/ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/test_ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/release/assert-full-gate-admission.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/release/validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/coverage/measure-strict-coverage.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/test_metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/release/metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/release/scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_strict_coverage_measure.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/test_coverage_ci_storage.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/test_pr_ci_full_gate.py": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/release/verification_state.py": (
        "scripts/test_verification_state.py", "scripts/test_receipt_refresh.py",
        "scripts/test_receipt_refresh_subprocess.py", "scripts/test_review_admission_wait.py",
    ),
    "scripts/test_release_validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/test_scoped_ci_contract.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/test_verification_state.py": ("scripts/test_verification_state.py",),
    "scripts/test_receipt_refresh.py": ("scripts/test_receipt_refresh.py",),
    "scripts/test_receipt_refresh_subprocess.py": ("scripts/test_receipt_refresh_subprocess.py",),
    "scripts/test_review_admission_wait.py": ("scripts/test_review_admission_wait.py",),
    "scripts/test_hook_policy.py": ("scripts/test_hook_policy.py",),
    "scripts/test_kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-kuc-release-readiness.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/test_release_readiness_routing.py": ("scripts/test_release_readiness_routing.py",),
}
AUDITED_WORKFLOW_READER_SOURCES = frozenset({
    "scripts/assert-kuc-release-readiness.py",
    "scripts/release/ci_verification_state.py",
    "scripts/release/ci_head_reuse.py",
    "scripts/release/metadata_attestation.py",
    "scripts/release/metadata_pipeline.py",
    "scripts/release/native_candidate_artifacts.py",
    "scripts/release/trusted_metadata_admission.py",
    "scripts/test_trusted_metadata_admission.py",
    "scripts/test_trusted_metadata_verification.py",
    "scripts/release/validation_scope.py",
    "scripts/release/verification_state.py",
    "scripts/release/verify-reusable-release-evidence.py",
    "scripts/test_assert_v070_recovery.py",
    "scripts/test_ci_verification_state.py",
    "scripts/test_ci_head_reuse.py",
    "scripts/test_coverage_ci_storage.py",
    "scripts/test_kuc_guardrails.py",
    "scripts/test_native_ime_contract_ci.py",
    "scripts/test_native_candidate_artifacts.py",
    "scripts/test_metadata_attestation.py",
    "scripts/test_pr_ci_full_gate.py",
    "scripts/test_publication_admission.py",
    "scripts/test_receipt_refresh.py",
    "scripts/test_receipt_refresh_subprocess.py",
    "scripts/test_release_validation_scope.py",
    "scripts/test_scoped_ci_contract.py",
    "scripts/test_strict_coverage_measure.py",
    "scripts/test_verification_state.py",
    "scripts/test_verify_reusable_release_evidence.py",
    "scripts/test_split_gate_evidence.py",
})
# This is the reviewed, non-refreshable source inventory for release/v0.7.1.
# It intentionally omits the verifier to avoid a self-referential digest.
AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = "5b6ad797cc38745652767c89b9eac4db1cd04033f56c429ee45c3c01fd8b57d6"
CONFIGURATION_PIPELINE = (
    ("ci-head-reuse", ("scripts/test_ci_head_reuse.py",)),
    ("metadata-attestation", ("scripts/test_metadata_attestation.py",)),
    ("strict-coverage-measure", ("scripts/test_strict_coverage_measure.py",)),
    ("publication-admission", ("scripts/test_publication_admission.py",)),
    ("scope-receipt", ("scripts/test_scope_receipt.py",)),
    ("pr-ci-full-gate", ("scripts/test_pr_ci_full_gate.py",)),
    ("coverage-ci-storage", ("scripts/test_coverage_ci_storage.py",)),
    ("reusable-evidence", ("scripts/test_verify_reusable_release_evidence.py",)),
    ("guardrails", ("scripts/test_kuc_guardrails.py",)),
    ("ci-verification-state", ("scripts/test_ci_verification_state.py",)),
    ("release-readiness-self-test", ("scripts/assert-kuc-release-readiness.py", "--self-test")),
    ("release-readiness", ("scripts/assert-kuc-release-readiness.py",)),
)
DOCUMENTATION_PIPELINE = (
    ("documentation-guardrails", ("scripts/assert-kuc-guardrails.py",)),
    ("release-readiness", ("scripts/assert-kuc-release-readiness.py",)),
    ("root-plan-task-drift", ("scripts/assert-root-plan-task-drift.py",)),
)
ENVIRONMENT_TOOLS = ("rtk", "just", "cargo", "rustc")
ENVIRONMENT_EXECUTABLE_VARIABLES = (
    "RUSTC",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC",
    "CARGO_BUILD_RUSTC_WRAPPER",
)
ENVIRONMENT_VALUE_VARIABLES = (
    "CARGO_HOME",
    "CARGO_TARGET_DIR",
    "CARGO_BUILD_JOBS",
    "CARGO_BUILD_TARGET",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTUP_TOOLCHAIN",
)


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


def configuration_digest_from_manifest(manifest: dict[str, str]) -> str:
    digest = hashlib.sha256()
    for path in sorted(path for path in manifest if refreshable_configuration_path(path)):
        digest.update(path.encode())
        digest.update(b"\0")
        digest.update(manifest[path].encode())
        digest.update(b"\0")
    return digest.hexdigest()


def context_digest(context: object) -> str | None:
    if not isinstance(context, dict):
        return None
    try:
        encoded = json.dumps(context, sort_keys=True).encode()
    except (TypeError, ValueError):
        return None
    return hashlib.sha256(encoded).hexdigest()


def environment_digest(repo: Path) -> str:
    digest = context_digest(local_context(repo))
    if digest is None:
        raise ValueError("local verification context is not serializable")
    return digest


def receipt_environment_matches_context(payload: dict[str, object]) -> bool:
    return payload.get("environment_digest") == context_digest(payload.get("local_context"))


def configuration_results_passed(results: object) -> bool:
    """Accept only the exact configured subprocess outcomes for this schema."""
    if not isinstance(results, list) or len(results) != len(CONFIGURATION_PIPELINE):
        return False
    return all(
        isinstance(result, dict)
        and result.get("name") == name
        and result.get("command") == ["python3", *arguments]
        and type(result.get("exit_code")) is int
        and result["exit_code"] == 0
        for result, (name, arguments) in zip(results, CONFIGURATION_PIPELINE, strict=True)
    )


def documentation_results_passed(results: object) -> bool:
    if not isinstance(results, list) or len(results) != len(DOCUMENTATION_PIPELINE):
        return False
    return all(
        isinstance(result, dict)
        and result.get("name") == name
        and result.get("command") == ["python3", *arguments]
        and type(result.get("exit_code")) is int
        and result["exit_code"] == 0
        for result, (name, arguments) in zip(results, DOCUMENTATION_PIPELINE, strict=True)
    )


def run_configuration_pipeline(repo: Path) -> list[dict[str, object]]:
    results = []
    for name, arguments in CONFIGURATION_PIPELINE:
        result = run_pipeline(repo, (name, (sys.executable, *arguments)))
        result["command"] = ["python3", *arguments]
        results.append(result)
    return results


def run_documentation_pipeline(repo: Path) -> list[dict[str, object]]:
    results = []
    for name, arguments in DOCUMENTATION_PIPELINE:
        result = run_pipeline(repo, (name, (sys.executable, *arguments)))
        result["command"] = ["python3", *arguments]
        results.append(result)
    return results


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


def scoped_results_passed(results: object, targets: tuple[str, ...]) -> bool:
    return bool(isinstance(results, list) and len(results) == len(targets) and all(
        isinstance(result, dict) and result.get("name") == f"scoped:{target}"
        and result.get("command") == ["python3", target] and result.get("exit_code") == 0
        for result, target in zip(results, targets, strict=True)
    ))


def run_scoped_pipeline(repo: Path, targets: tuple[str, ...]) -> list[dict[str, object]]:
    results = []
    for target in targets:
        result = run_pipeline(repo, (f"scoped:{target}", (sys.executable, target)))
        result["command"] = ["python3", target]
        results.append(result)
    return results


def reuse_staged_scoped_results(
    repo: Path, payload: dict[str, object], changed: list[str], targets: tuple[str, ...],
    environment: str,
) -> list[dict[str, object]] | None:
    """Reuse only a successful pre-commit run for the exact committed tree."""
    try:
        common = Path(command_output(repo, "git", "rev-parse", "--git-common-dir").strip())
        proof_path = (common if common.is_absolute() else repo / common) / "kuc-scoped-validation/staged-proof-v1.json"
        proof = json.loads(proof_path.read_text(encoding="utf-8"))
        proof_path.unlink()
        paths = sorted(command_output(repo, "git", "diff", "--name-only", "--no-renames", "HEAD^", "HEAD").splitlines())
        parent = command_output(repo, "git", "rev-parse", "HEAD^").strip()
        tree = command_output(repo, "git", "rev-parse", "HEAD^{tree}").strip()
        parent_receipt = json.loads(command_output(repo, "git", "show", f"HEAD^:{RECEIPT_RELATIVE}"))
        selected = proof.get("targets")
        results = proof.get("results")
        if (
            proof.get("schema_version") != 1 or proof.get("head") != parent
            or parent_receipt != payload or proof.get("staged_tree") != tree
            or proof.get("changed_paths") != paths or paths != changed
            or proof.get("environment_digest") != environment
            or proof.get("local_context") != payload.get("local_context")
            or context_digest(proof.get("local_context")) != environment
            or not isinstance(selected, list) or not isinstance(results, list)
            or len(selected) != len(results) or len(set(selected)) != len(selected)
            or any(not isinstance(name, str) for name in selected)
            or any(result != {"command": ["python3", name], "exit_code": 0} for name, result in zip(selected, results, strict=True))
            or not set(targets).issubset(selected)
        ):
            return None
        return [{"name": f"scoped:{target}", "command": ["python3", target], "exit_code": 0} for target in targets]
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError, json.JSONDecodeError):
        return None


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


def utc_now() -> str:
    return datetime.now(timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")


def command_output(repo: Path, *command: str) -> str:
    return subprocess.run(command, cwd=repo, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def git_head(repo: Path) -> str:
    return command_output(repo, "git", "rev-parse", "HEAD").strip()


def worktree_clean(repo: Path) -> bool:
    return not command_output(repo, "git", "status", "--porcelain", "--untracked-files=all")


def relevant_path(relative: str) -> bool:
    """証跡の自己参照による指紋の循環を防ぎ、文書だけの変更で製品検査を繰り返さない。"""
    return relative not in EXCLUDED_DIGEST_PATHS and not relative.startswith(EXCLUDED_DIGEST_PREFIXES)


def input_digest(repo: Path) -> str:
    digest = hashlib.sha256()
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    for relative in sorted(path for path in tracked if path and relevant_path(path)):
        path = repo / relative
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(path.read_bytes())
        digest.update(b"\0")
    return digest.hexdigest()


def tracked_input_manifest(repo: Path) -> dict[str, str]:
    """Hash every tracked input except the self-referential receipt."""
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    return {
        relative: hashlib.sha256((repo / relative).read_bytes()).hexdigest()
        for relative in sorted(
            path
            for path in tracked
            if path and path not in MANIFEST_EXCLUDED_PATHS
        )
    }


def workflow_reader_sources(repo: Path) -> frozenset[str]:
    """Find tracked script sources that declare a GitHub workflow path."""
    tracked = command_output(repo, "git", "ls-files", "-z").split("\0")
    return frozenset(
        path
        for path in tracked
        if path.startswith("scripts/")
        and b".github/workflows" in (repo / path).read_bytes()
    )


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


def valid_manifest(value: object) -> bool:
    return isinstance(value, dict) and all(
        isinstance(path, str)
        and isinstance(digest, str)
        and len(digest) == 64
        and all(character in "0123456789abcdef" for character in digest)
        for path, digest in value.items()
    )


def workflow_path(path: str) -> bool:
    return path in REUSABLE_WORKFLOW_PATHS


def refreshable_configuration_path(path: str) -> bool:
    """Only reviewed workflow data may reuse unchanged product verification."""
    return workflow_path(path)


def documentation_path(path: str) -> bool:
    """文書・作業規約だけの再検査は明示した追跡対象に限定する。"""
    return path.startswith("docs/") or path in RULE_ONLY_PATHS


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


def review_receipt_state(body: str) -> dict[str, object] | None:
    marker = "<!-- codex-review-state:v1 "
    start = body.find(marker)
    end = body.find(" -->", start)
    if start < 0 or end < 0:
        return None
    try:
        state = json.loads(body[start + len(marker):end]).get("code_review")
    except (AttributeError, json.JSONDecodeError):
        return None
    return state if isinstance(state, dict) else None


def review_receipt_matches(body: str, head_sha: str) -> bool:
    state = review_receipt_state(body)
    return bool(state and state.get("commit_sha") == head_sha and state.get("status") == "completed")


def unresolved_thread_count(pages: Iterable[object]) -> int:
    unresolved = 0
    for page in pages:
        try:
            nodes = page["data"]["repository"]["pullRequest"]["reviewThreads"]["nodes"]
        except (KeyError, TypeError):
            raise ValueError("review-thread GraphQL response is incomplete") from None
        if not isinstance(nodes, list):
            raise ValueError("review-thread GraphQL nodes must be a list")
        for node in nodes:
            if not isinstance(node, dict) or type(node.get("isResolved")) is not bool:
                raise ValueError("review-thread resolution state is invalid")
            unresolved += not node["isResolved"]
    return unresolved


def flatten_pages(payload: object) -> list[object]:
    if not isinstance(payload, list):
        raise ValueError("paginated GitHub response must be a JSON list")
    return [item for page in payload for item in (page if isinstance(page, list) else [page])]


def gh_json(command: list[str]) -> object:
    completed = subprocess.run(command, check=True, capture_output=True, text=True, encoding="utf-8")
    return json.loads(completed.stdout)


def pr_head_sha(repository: str, pr_number: int) -> str:
    payload = gh_json(["gh", "api", f"repos/{repository}/pulls/{pr_number}"])
    try:
        head_sha = payload["head"]["sha"]
    except (KeyError, TypeError):
        raise ValueError("pull request head SHA is missing") from None
    if not isinstance(head_sha, str) or not head_sha:
        raise ValueError("pull request head SHA is invalid")
    return head_sha


def verify_metadata_attestation(
    repo: Path, repository: str, pr_number: int, base_sha: str, head_sha: str,
    head_ref: str, run_id: int, attestation: Path,
) -> bool:
    result = subprocess.run(
        (
            sys.executable, str(Path(__file__).with_name("trusted_metadata_admission.py")),
            "verify-admission", "--repo", str(repo), "--repository", repository,
            "--pr-number", str(pr_number), "--base-sha", base_sha,
            "--head-sha", head_sha, "--head-ref", head_ref, "--run-id", str(run_id),
            "--attestation", str(attestation),
        ),
        check=False, capture_output=True, text=True,
    )
    return result.returncode == 0


def metadata_only_trusted_admission(repo: Path, repository: str, pr_number: int, expected_head: str) -> bool:
    """検証済みartifactを現行PR/base/headへ再結合できた場合だけ受け入れる。"""
    pull_request = gh_json(["gh", "api", f"repos/{repository}/pulls/{pr_number}"])
    if not isinstance(pull_request, dict):
        return False
    head = pull_request.get("head")
    base = pull_request.get("base")
    base_sha = base.get("sha") if isinstance(base, dict) else None
    head_sha = head.get("sha") if isinstance(head, dict) else None
    head_ref = head.get("ref") if isinstance(head, dict) else None
    if (
        not isinstance(base_sha, str) or not isinstance(head_sha, str)
        or not isinstance(head_ref, str) or head_sha != expected_head
    ):
        return False
    try:
        changed = subprocess.run(
            ("git", "--no-replace-objects", "-C", str(repo), "diff", "--name-only", f"{base_sha}..{head_sha}"),
            check=True,
            capture_output=True,
            text=True,
            encoding="utf-8",
        ).stdout.splitlines()
    except (OSError, subprocess.CalledProcessError):
        return False
    if set(changed) != METADATA_ONLY_PATHS:
        return False
    runs = gh_json([
        "gh", "api",
        f"repos/{repository}/actions/workflows/metadata-attestation-admission.yml/runs?event=pull_request_target&status=success&head_sha={head_sha}&per_page=100",
    ])
    workflow_runs = runs.get("workflow_runs") if isinstance(runs, dict) else None
    if not isinstance(workflow_runs, list):
        return False
    with tempfile.TemporaryDirectory(prefix="kuc-trusted-metadata-") as directory:
        for run in workflow_runs:
            if not isinstance(run, dict):
                continue
            run_id = run.get("id")
            if (
                not isinstance(run_id, int) or run_id <= 0
                or run.get("head_sha") != head_sha
                or run.get("event") != "pull_request_target"
                or run.get("path") != ".github/workflows/metadata-attestation-admission.yml"
                or run.get("status") != "completed" or run.get("conclusion") != "success"
                or not isinstance(run.get("repository"), dict)
                or run["repository"].get("full_name") != repository
            ):
                continue
            candidate = Path(directory) / str(run_id)
            candidate.mkdir()
            downloaded = subprocess.run(
                ("gh", "run", "download", str(run_id), "--repo", repository,
                 "--name", "kuc-trusted-metadata-attestation", "--dir", str(candidate)),
                check=False, capture_output=True, text=True,
            )
            if downloaded.returncode != 0:
                continue
            attestations = list(candidate.rglob("metadata-attestation.json"))
            if len(attestations) != 1:
                continue
            if verify_metadata_attestation(
                repo, repository, pr_number, base_sha, head_sha, head_ref, run_id, attestations[0],
            ):
                return True
    return False


def latest_review_state(comments: Iterable[object], head_sha: str) -> dict[str, object] | None:
    matching = [
        comment for comment in comments
        if isinstance(comment, dict)
        and isinstance(comment.get("user"), dict)
        and comment["user"].get("login") == TRUSTED_BOT
        and comment["user"].get("type") == "Bot"
        and isinstance(comment.get("body"), str)
        and (review_receipt_state(comment["body"]) or {}).get("commit_sha") == head_sha
    ]
    latest = max(
        matching,
        key=lambda comment: (str(comment.get("updated_at", "")), str(comment.get("id", ""))),
        default=None,
    )
    if not latest:
        return None
    state = review_receipt_state(latest["body"])
    return state if state and state.get("commit_sha") == head_sha else None


def latest_review_complete(comments: Iterable[object], head_sha: str) -> bool:
    state = latest_review_state(comments, head_sha)
    return bool(state and state.get("status") == "completed")


def live_review_flags(repository: str, pr_number: int, head_sha: str) -> dict[str, object]:
    comments = flatten_pages(gh_json([
        "gh", "api", "--paginate", "--slurp", f"repos/{repository}/issues/{pr_number}/comments?per_page=100",
    ]))
    owner, name = repository.split("/", 1)
    query = (
        "query($owner:String!,$repo:String!,$number:Int!,$endCursor:String){repository(owner:$owner,name:$repo){"
        "pullRequest(number:$number){reviewThreads(first:100,after:$endCursor){nodes{isResolved}pageInfo{hasNextPage,endCursor}}}}}"
    )
    pages = flatten_pages(gh_json([
        "gh", "api", "graphql", "--paginate", "--slurp", "-f", f"query={query}",
        "-F", f"owner={owner}", "-F", f"repo={name}", "-F", f"number={pr_number}", "-F", "endCursor=null",
    ]))
    review_state = latest_review_state(comments, head_sha)
    return {
        "review_complete": bool(review_state and review_state.get("status") == "completed"),
        "review_status": review_state.get("status") if review_state else None,
        "unresolved_threads": unresolved_thread_count(pages),
        "review_head_sha": head_sha,
    }


def wait_for_review(
    repository: str,
    pr_number: int,
    expected_head_sha: str,
    timeout_seconds: float = 1_200,
    poll_seconds: float = 10,
    *,
    monotonic: Any = time.monotonic,
    sleep: Any = time.sleep,
) -> dict[str, object]:
    """同一headの自動レビューだけを待ち、更新・失敗・期限切れは通さない。"""
    deadline = monotonic() + timeout_seconds
    while True:
        if pr_head_sha(repository, pr_number) != expected_head_sha:
            raise ValueError("GitHub PR head changed while waiting for automatic review")
        review = live_review_flags(repository, pr_number, expected_head_sha)
        status = review.get("review_status")
        if status == "completed":
            return review
        if status in {"failed", "error", "cancelled"}:
            raise ValueError("automatic review failed for the expected PR head")
        if status not in {None, "in_progress", "running"}:
            raise ValueError("automatic review returned an unexpected state for the expected PR head")
        remaining = deadline - monotonic()
        if remaining <= 0:
            raise ValueError("timed out waiting for automatic review of the expected PR head")
        sleep(min(poll_seconds, remaining))


def run_pipeline(repo: Path, step: tuple[str, tuple[str, ...]]) -> dict[str, object]:
    name, command = step
    started_at = utc_now()
    result = subprocess.run(command, cwd=repo, check=False)
    return {
        "name": name,
        "command": list(command),
        "exit_code": result.returncode,
        "started_at": started_at,
        "finished_at": utc_now(),
    }


def write_receipt(receipt: Path, payload: dict[str, object]) -> None:
    receipt.parent.mkdir(parents=True, exist_ok=True)
    receipt.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def file_identity(path: Path, label: str) -> dict[str, str]:
    try:
        resolved = path.expanduser().resolve(strict=True)
        return {
            "path": str(resolved),
            "sha256": hashlib.sha256(resolved.read_bytes()).hexdigest(),
        }
    except OSError as error:
        raise ValueError(f"local verification environment cannot identify {label}") from error


def command_identity(command: str) -> dict[str, str]:
    path = shutil.which(command)
    if path is None:
        raise ValueError(f"local verification environment cannot find {command}")
    return file_identity(Path(path), command)


def configured_executable_identity(name: str) -> dict[str, str] | None:
    value = os.environ.get(name)
    if not value:
        return None
    path = Path(value)
    if path.parent == Path("."):
        resolved = shutil.which(value)
        if resolved is None:
            raise ValueError(f"local verification environment cannot find {name}")
        path = Path(resolved)
    return {"configured_as": value, **file_identity(path, name)}


def cargo_configuration_identity(repo: Path) -> list[dict[str, str]]:
    paths: list[Path] = []
    directory = repo.resolve()
    while True:
        paths.extend((directory / ".cargo" / "config.toml", directory / ".cargo" / "config"))
        if directory.parent == directory:
            break
        directory = directory.parent
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    paths.extend((cargo_home / "config.toml", cargo_home / "config"))
    return [file_identity(path, "Cargo configuration") for path in paths if path.is_file()]


def local_context(repo: Path) -> dict[str, object]:
    return {
        "platform": sys.platform,
        "python": sys.version.split()[0],
        "python_executable": file_identity(Path(sys.executable), "Python executable"),
        "tools": {tool: command_identity(tool) for tool in ENVIRONMENT_TOOLS},
        "configured_executables": {
            name: configured_executable_identity(name)
            for name in ENVIRONMENT_EXECUTABLE_VARIABLES
        },
        "cargo_configuration": cargo_configuration_identity(repo),
        "environment_values": {
            name: os.environ.get(name)
            for name in ENVIRONMENT_VALUE_VARIABLES
        },
        "cargo": command_output(repo, "cargo", "--version").strip(),
        "rustc": command_output(repo, "rustc", "--version").strip(),
        "cargo_profile_dev_debug": os.environ.get("CARGO_PROFILE_DEV_DEBUG"),
        "cargo_profile_test_debug": os.environ.get("CARGO_PROFILE_TEST_DEBUG"),
        "cargo_profile_dev_opt_level": os.environ.get("CARGO_PROFILE_DEV_OPT_LEVEL"),
        "cargo_profile_test_opt_level": os.environ.get("CARGO_PROFILE_TEST_OPT_LEVEL"),
        "cargo_profile_dev_debug_assertions": os.environ.get("CARGO_PROFILE_DEV_DEBUG_ASSERTIONS"),
        "cargo_profile_test_debug_assertions": os.environ.get("CARGO_PROFILE_TEST_DEBUG_ASSERTIONS"),
        "cargo_profile_dev_overflow_checks": os.environ.get("CARGO_PROFILE_DEV_OVERFLOW_CHECKS"),
        "cargo_profile_test_overflow_checks": os.environ.get("CARGO_PROFILE_TEST_OVERFLOW_CHECKS"),
    }


def produce(repo: Path, receipt: Path) -> dict[str, object]:
    if not worktree_clean(repo):
        raise ValueError("local verification requires a clean worktree before execution")
    before = input_digest(repo)
    manifest_before = tracked_input_manifest(repo)
    pipeline = [run_pipeline(repo, APPROVED_PIPELINE)]
    documentation_results = run_documentation_pipeline(repo)
    after = input_digest(repo)
    manifest_after = tracked_input_manifest(repo)
    if before != after:
        raise ValueError("local verification inputs changed during the approved pipeline")
    if manifest_before != manifest_after:
        raise ValueError("tracked verification inputs changed during the approved pipeline")
    if not worktree_clean(repo):
        raise ValueError("local verification pipeline left the worktree dirty")
    payload = {
        "schema_version": SCHEMA_VERSION,
        "actual_head_sha": git_head(repo),
        "worktree_clean": True,
        "input_digest": after,
        "input_digest_before": before,
        "input_digest_after": after,
        "tracked_input_manifest": manifest_after,
        "product_digest": product_digest_from_manifest(manifest_after),
        "configuration_digest": configuration_digest_from_manifest(manifest_after),
        "documentation_digest": documentation_digest_from_manifest(manifest_after),
        "documentation_targets": [name for name, _ in DOCUMENTATION_PIPELINE],
        "documentation_results": documentation_results,
        "verification_mode": "full",
        "environment_digest": environment_digest(repo),
        "workflow_source_audit_fingerprint": workflow_source_audit_fingerprint(repo),
        "pipeline": pipeline,
        "local_context": local_context(repo),
        "created_at": utc_now(),
    }
    write_receipt(receipt, payload)
    return payload


def context_matches(receipt_context: object, repo: Path, require_context: bool) -> bool | str:
    if not require_context:
        return "not_required"
    return receipt_context == local_context(repo)


def verify_local_receipt(repo: Path, receipt: Path, require_context: bool = True) -> dict[str, object]:
    flags: dict[str, object] = {
        "receipt_present": receipt.is_file(),
        "actual_head_sha": git_head(repo),
        "worktree_clean": worktree_clean(repo),
    }
    if not receipt.is_file():
        return flags
    try:
        payload = json.loads(receipt.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        flags["receipt_valid"] = False
        return flags
    if not isinstance(payload, dict) or type(payload.get("schema_version")) is not int or payload["schema_version"] != SCHEMA_VERSION:
        flags["receipt_valid"] = False
        return flags
    flags["receipt_valid"] = True
    if flags["worktree_clean"] is not True:
        flags.update({"input_digest_matches": False, "pipeline_passed": False, "local_context_matches": "unknown"})
        return flags
    current_digest = input_digest(repo)
    current_manifest = tracked_input_manifest(repo)
    reuse_mode = manifest_reuse_mode(payload.get("tracked_input_manifest"), current_manifest)
    flags["tracked_input_manifest_matches"] = reuse_mode == "exact"
    flags["input_digest_matches"] = (
        payload.get("input_digest") == current_digest
        and payload.get("input_digest_before") == current_digest
        and payload.get("input_digest_after") == current_digest
        and reuse_mode == "exact"
    )
    flags["documentation_passed"] = (
        payload.get("documentation_digest") == documentation_digest_from_manifest(current_manifest)
        and payload.get("documentation_targets") == [name for name, _ in DOCUMENTATION_PIPELINE]
        and documentation_results_passed(payload.get("documentation_results"))
    )
    if refreshed_receipt_matches_full_gate(payload, current_manifest):
        flags["input_digest_matches"] = True
    pipeline = payload.get("pipeline")
    flags["pipeline_passed"] = (
        isinstance(pipeline, list)
        and len(pipeline) == 1
        and isinstance(pipeline[0], dict)
        and pipeline[0].get("name") == APPROVED_PIPELINE[0]
        and pipeline[0].get("command") == list(APPROVED_PIPELINE[1])
        and type(pipeline[0].get("exit_code")) is int
        and pipeline[0]["exit_code"] == 0
    )
    flags["local_context_matches"] = context_matches(payload.get("local_context"), repo, require_context)
    flags["receipt_head_matches_checkout"] = payload.get("actual_head_sha") == flags["actual_head_sha"]
    return flags


def local_accepted(flags: dict[str, object], require_context: bool = True, metadata_admitted: bool = False) -> bool:
    required = ("receipt_valid", "worktree_clean", "pipeline_passed", "documentation_passed")
    if require_context:
        required += ("local_context_matches",)
    return all(flags.get(name) is True for name in required) and (
        flags.get("input_digest_matches") is True or metadata_admitted
    )


def merge_accepted(local: dict[str, object], pr_head_sha: str, ci: dict[str, object], metadata_admitted: bool = False) -> bool:
    return (
        local_accepted(local, metadata_admitted=metadata_admitted)
        and local.get("review_complete") is True
        and local.get("actual_head_sha") == pr_head_sha
        and ci.get("full_ci_passed") is True
    )


def checkout_matches(actual_head: str, pr_head: str, environment: dict[str, str]) -> bool:
    if environment.get("GITHUB_ACTIONS") == "true":
        expected = environment.get("GITHUB_SHA")
        return bool(expected) and actual_head == expected
    return actual_head == pr_head


def requires_local_context(args: argparse.Namespace) -> bool:
    return args.command == "verify" and not getattr(args, "full_gate", False)


def parse_args(arguments: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--receipt", type=Path, default=RECEIPT_RELATIVE)
    subcommands = parser.add_subparsers(dest="command", required=True)
    subcommands.add_parser("produce")
    subcommands.add_parser("refresh")
    for name in ("verify", "inspect"):
        command = subcommands.add_parser(name)
        command.add_argument("--repository")
        command.add_argument("--pr-number", type=int)
        command.add_argument("--expected-pr-head")
    verify = subcommands.choices["verify"]
    verify.add_argument("--ready", action="store_true")
    verify.add_argument("--full-gate", action="store_true")
    verify.add_argument("--merge", action="store_true")
    verify.add_argument("--wait-for-review", action="store_true")
    verify.add_argument("--metadata-scope", action="store_true")
    return parser.parse_args(arguments)


def main() -> int:
    args = parse_args()
    repo = args.repo.resolve()
    receipt = (repo / args.receipt).resolve() if not args.receipt.is_absolute() else args.receipt
    try:
        if args.command == "refresh":
            if not worktree_clean(repo):
                raise ValueError("receipt refresh requires a clean worktree")
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            current = tracked_input_manifest(repo)
            mode = manifest_reuse_mode(payload.get("tracked_input_manifest"), current)
            if mode not in {"configuration", "documentation", "scoped-non-product"}:
                if (
                    payload.get("workflow_source_audit_fingerprint") != AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT
                    or workflow_source_audit_fingerprint(repo) != AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT
                    or workflow_reader_sources(repo) != AUDITED_WORKFLOW_READER_SOURCES
                ):
                    raise ValueError("refreshable source audit changed; full product verification is required")
                raise ValueError("full product verification is required for this change")
            if mode == "configuration" and (
                payload.get("workflow_source_audit_fingerprint") != workflow_source_audit_fingerprint(repo)
                or workflow_reader_sources(repo) != AUDITED_WORKFLOW_READER_SOURCES
            ):
                raise ValueError("refreshable source audit changed; full product verification is required")
            if mode == "configuration":
                validate_refresh_inputs(payload, current, environment_digest(repo), mode)
                results = run_configuration_pipeline(repo)
                refreshed = refresh_workflow_receipt(
                    payload, current, environment_digest(repo), results,
                )
            elif mode == "documentation":
                validate_refresh_inputs(payload, current, environment_digest(repo), mode)
                results = run_documentation_pipeline(repo)
                refreshed = refresh_documentation_receipt(
                    payload, current, environment_digest(repo), results,
                )
            else:
                target = scoped_targets(payload.get("tracked_input_manifest"), current)
                if target is None:
                    raise ValueError("scoped receipt refresh requires mapped tooling changes")
                results = reuse_staged_scoped_results(repo, payload, target[0], target[1], environment_digest(repo))
                if results is None:
                    results = run_scoped_pipeline(repo, target[1])
                refreshed = refresh_scoped_receipt(
                    payload, current, environment_digest(repo), git_head(repo), workflow_source_audit_fingerprint(repo), results,
                )
            write_receipt(receipt, refreshed)
            print(json.dumps(refreshed, sort_keys=True))
            return 0
        if args.command == "produce":
            payload = produce(repo, receipt)
            print(json.dumps(payload, sort_keys=True))
            return 0 if (
                all(step["exit_code"] == 0 for step in payload["pipeline"])
                and documentation_results_passed(payload["documentation_results"])
            ) else 1
        if args.command == "verify":
            if sum((args.ready, args.full_gate, args.merge)) != 1:
                raise ValueError("verify requires exactly one of --ready, --full-gate, or --merge")
            if args.wait_for_review and not args.full_gate:
                raise ValueError("--wait-for-review is only valid with --full-gate")
            if (args.full_gate or args.merge) and not args.expected_pr_head:
                raise ValueError("--full-gate and --merge require --expected-pr-head")
            if args.metadata_scope and not (args.ready or args.full_gate or args.merge):
                raise ValueError("--metadata-scope requires --ready, --full-gate, or --merge")
        metadata_admitted = False
        if (
            args.command == "verify" and args.metadata_scope and (args.ready or args.full_gate or args.merge)
            and args.repository and args.pr_number and args.expected_pr_head
        ):
            try:
                metadata_admitted = metadata_only_trusted_admission(
                    repo, args.repository, args.pr_number, args.expected_pr_head,
                )
            except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError):
                metadata_admitted = False
        require_context = requires_local_context(args)
        local = verify_local_receipt(repo, receipt, require_context=require_context)
        if metadata_admitted:
            local["metadata_only_trusted_admission"] = True
        if args.command == "inspect" and (not args.repository or not args.pr_number):
            local["review_complete"] = "unknown"
            local["full_ci_passed"] = "unknown"
            print(json.dumps(local, sort_keys=True))
            return 0
        if args.command == "verify" and not local_accepted(local, require_context=require_context, metadata_admitted=metadata_admitted):
            local.update({"review_complete": "unknown", "full_ci_passed": "unknown", "ready": False, "admit_full_gate": False, "merge": False})
            print(json.dumps(local, sort_keys=True))
            return 1
        if not args.repository or not args.pr_number:
            raise ValueError(f"{args.command} requires --repository and --pr-number")
        head_sha = pr_head_sha(args.repository, args.pr_number)
        if args.expected_pr_head and args.expected_pr_head != head_sha:
            raise ValueError("GitHub PR head SHA does not match --expected-pr-head")
        local["checkout_matches_expected"] = checkout_matches(
            str(local["actual_head_sha"]),
            head_sha,
            os.environ,
        )
        if args.command == "verify" and args.full_gate and not local["checkout_matches_expected"]:
            local.update({"review_complete": "unknown", "full_ci_passed": "unknown", "ready": False, "admit_full_gate": False, "merge": False})
            print(json.dumps(local, sort_keys=True))
            return 1
        review = (
            wait_for_review(args.repository, args.pr_number, head_sha)
            if getattr(args, "wait_for_review", False)
            else live_review_flags(args.repository, args.pr_number, head_sha)
        )
        local.update(review)
        local["review_complete"] = review["review_complete"] is True and review["unresolved_threads"] == 0
        admission = (
            local_accepted(local, require_context=require_context, metadata_admitted=metadata_admitted)
            and local["review_complete"] is True
            and local["checkout_matches_expected"] is True
        )
        local_head_matches_review = local.get("actual_head_sha") == head_sha
        local["ready"] = admission and local_head_matches_review if args.command == "verify" and args.ready else False
        local["admit_full_gate"] = admission if args.command == "verify" and args.full_gate else False
        if args.command == "verify" and args.merge:
            from ci_verification_state import inspect_ci
            ci = inspect_ci(args.repository, args.pr_number, head_sha)
            local["full_ci_passed"] = ci.get("full_ci_passed", False)
            local["merge"] = merge_accepted(local, head_sha, ci, metadata_admitted=metadata_admitted)
        elif args.command == "inspect":
            from ci_verification_state import inspect_ci
            ci = inspect_ci(args.repository, args.pr_number, head_sha)
            local["full_ci_passed"] = ci.get("full_ci_passed", False)
            local["full_ci_evidence"] = ci.get("evidence", [])
            local["merge"] = False
        else:
            local["full_ci_passed"] = "unknown"
            local["merge"] = False
        print(json.dumps(local, sort_keys=True))
        if args.command == "inspect":
            return 0
        if args.merge:
            return 0 if local["merge"] is True else 1
        return 0 if local["ready"] is True or local["admit_full_gate"] is True else 1
    except (OSError, ValueError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        print(json.dumps({"error": str(error)}, sort_keys=True), file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
