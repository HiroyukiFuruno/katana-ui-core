from __future__ import annotations
import argparse
import json
from pathlib import Path
from verification_state_configured_executable_identity import context_matches
from verification_state_context import (
    APPROVED_PIPELINE,
    DOCUMENTATION_PIPELINE,
    RECEIPT_RELATIVE,
    SCHEMA_VERSION,
)
from verification_state_context_digest import (
    documentation_results_passed,
    git_head,
    input_digest,
    tracked_input_manifest,
    worktree_clean,
)
from verification_state_refreshed_receipt_matches_full_gate import (
    manifest_reuse_mode,
    refreshed_receipt_matches_full_gate,
)
from verification_state_valid_manifest import documentation_digest_from_manifest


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
