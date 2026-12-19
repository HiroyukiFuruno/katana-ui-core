from __future__ import annotations
import os
from pathlib import Path
import shutil
import sys
from verification_state_context import (
    APPROVED_PIPELINE,
    DOCUMENTATION_PIPELINE,
    ENVIRONMENT_EXECUTABLE_VARIABLES,
    ENVIRONMENT_TOOLS,
    ENVIRONMENT_VALUE_VARIABLES,
    SCHEMA_VERSION,
)
from verification_state_context_digest import (
    command_output,
    context_digest,
    git_head,
    input_digest,
    tracked_input_manifest,
    utc_now,
    worktree_clean,
)
from verification_state_latest_review_state import (
    command_identity,
    file_identity,
    run_documentation_pipeline,
    run_pipeline,
    write_receipt,
)
from verification_state_refreshed_receipt_matches_full_gate import workflow_source_audit_fingerprint
from verification_state_valid_manifest import (
    configuration_digest_from_manifest,
    documentation_digest_from_manifest,
    product_digest_from_manifest,
)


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


def environment_digest(repo: Path) -> str:
    digest = context_digest(local_context(repo))
    if digest is None:
        raise ValueError("local verification context is not serializable")
    return digest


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
