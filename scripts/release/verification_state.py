#!/usr/bin/env python3
"""検査・レビュー・Git状態を対象ソースへ結び付け、古い成功による工程進行を防ぐ。"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from datetime import datetime, timezone
from typing import Any, Iterable


SCHEMA_VERSION = 1
RECEIPT_RELATIVE = Path("ci/local-verification.json")
TRUSTED_BOT = "chatgpt-codex-connector[bot]"
APPROVED_PIPELINE = ("local-verification-pipeline", ("rtk", "proxy", "just", "local-verification-pipeline"))
EXCLUDED_DIGEST_PATHS = frozenset({"ci/local-verification.json"})
EXCLUDED_DIGEST_PREFIXES = ("docs/", "tmp/")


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


def latest_review_complete(comments: Iterable[object], head_sha: str) -> bool:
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
    return bool(latest and review_receipt_matches(latest["body"], head_sha))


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
    return {
        "review_complete": latest_review_complete(comments, head_sha),
        "unresolved_threads": unresolved_thread_count(pages),
        "review_head_sha": head_sha,
    }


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


def local_context(repo: Path) -> dict[str, object]:
    return {
        "platform": sys.platform,
        "python": sys.version.split()[0],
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
        "cargo_build_jobs": os.environ.get("CARGO_BUILD_JOBS"),
        "cargo_build_target": os.environ.get("CARGO_BUILD_TARGET"),
        "rustflags": os.environ.get("RUSTFLAGS"),
        "cargo_encoded_rustflags": os.environ.get("CARGO_ENCODED_RUSTFLAGS"),
        "rustup_toolchain": os.environ.get("RUSTUP_TOOLCHAIN"),
    }


def produce(repo: Path, receipt: Path) -> dict[str, object]:
    if not worktree_clean(repo):
        raise ValueError("local verification requires a clean worktree before execution")
    before = input_digest(repo)
    pipeline = [run_pipeline(repo, APPROVED_PIPELINE)]
    after = input_digest(repo)
    if before != after:
        raise ValueError("local verification inputs changed during the approved pipeline")
    if not worktree_clean(repo):
        raise ValueError("local verification pipeline left the worktree dirty")
    payload = {
        "schema_version": SCHEMA_VERSION,
        "actual_head_sha": git_head(repo),
        "worktree_clean": True,
        "input_digest": after,
        "input_digest_before": before,
        "input_digest_after": after,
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
    flags["input_digest_matches"] = (
        payload.get("input_digest") == current_digest
        and payload.get("input_digest_before") == current_digest
        and payload.get("input_digest_after") == current_digest
    )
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


def local_accepted(flags: dict[str, object], require_context: bool = True) -> bool:
    required = ("receipt_valid", "worktree_clean", "input_digest_matches", "pipeline_passed")
    if require_context:
        required += ("local_context_matches",)
    return all(flags.get(name) is True for name in required)


def merge_accepted(local: dict[str, object], pr_head_sha: str, ci: dict[str, object]) -> bool:
    return (
        local_accepted(local)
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
    for name in ("verify", "inspect"):
        command = subcommands.add_parser(name)
        command.add_argument("--repository")
        command.add_argument("--pr-number", type=int)
        command.add_argument("--expected-pr-head")
    verify = subcommands.choices["verify"]
    verify.add_argument("--ready", action="store_true")
    verify.add_argument("--full-gate", action="store_true")
    verify.add_argument("--merge", action="store_true")
    return parser.parse_args(arguments)


def main() -> int:
    args = parse_args()
    repo = args.repo.resolve()
    receipt = (repo / args.receipt).resolve() if not args.receipt.is_absolute() else args.receipt
    try:
        if args.command == "produce":
            payload = produce(repo, receipt)
            print(json.dumps(payload, sort_keys=True))
            return 0 if all(step["exit_code"] == 0 for step in payload["pipeline"]) else 1
        if args.command == "verify":
            if sum((args.ready, args.full_gate, args.merge)) != 1:
                raise ValueError("verify requires exactly one of --ready, --full-gate, or --merge")
            if (args.full_gate or args.merge) and not args.expected_pr_head:
                raise ValueError("--full-gate and --merge require --expected-pr-head")
        require_context = requires_local_context(args)
        local = verify_local_receipt(repo, receipt, require_context=require_context)
        if args.command == "inspect" and (not args.repository or not args.pr_number):
            local["review_complete"] = "unknown"
            local["full_ci_passed"] = "unknown"
            print(json.dumps(local, sort_keys=True))
            return 0
        if args.command == "verify" and not local_accepted(local, require_context=require_context):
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
        review = live_review_flags(args.repository, args.pr_number, head_sha)
        local.update(review)
        local["review_complete"] = review["review_complete"] is True and review["unresolved_threads"] == 0
        admission = (
            local_accepted(local, require_context=require_context)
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
            local["merge"] = merge_accepted(local, head_sha, ci)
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
