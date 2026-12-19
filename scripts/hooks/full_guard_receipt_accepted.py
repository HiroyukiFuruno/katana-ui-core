from __future__ import annotations
import argparse
import subprocess
import sys
from pathlib import Path
from full_guard_receipt_command_output import (
    capture,
    checkout_is_clean,
    commit_tree,
    environment_identity,
    now_seconds,
    receipt_path,
    receipt_payload,
)
from full_guard_receipt_context import COMMAND, MAX_AGE_SECONDS, SCHEMA_VERSION, SCOPE


def accepted(
    repo: Path,
    commit: str,
    receipt: Path | None = None,
    *,
    now: int | None = None,
    environment: dict[str, object] | None = None,
) -> bool:
    if not checkout_is_clean(repo):
        return False
    payload = receipt_payload(receipt_path(repo) if receipt is None else receipt)
    if payload is None:
        return False
    created_at, expires_at = payload.get("created_at"), payload.get("expires_at")
    current_time = now_seconds(now)
    if (
        type(created_at) is not int
        or type(expires_at) is not int
        or created_at > current_time
        or expires_at < current_time
        or expires_at - created_at != MAX_AGE_SECONDS
    ):
        return False
    try:
        tree = commit_tree(repo, commit)
    except (OSError, subprocess.CalledProcessError, ValueError):
        return False
    return (
        payload.get("schema_version") == SCHEMA_VERSION
        and payload.get("scope") == SCOPE
        and payload.get("command") == list(COMMAND)
        and payload.get("source_tree") == tree
        and payload.get("environment") == (environment_identity(repo) if environment is None else environment)
    )


def main(arguments: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    sub = parser.add_subparsers(dest="command", required=True)
    capture_parser = sub.add_parser("capture")
    capture_parser.add_argument("--tree", required=True)
    verify_parser = sub.add_parser("verify")
    verify_parser.add_argument("--commit", required=True)
    args = parser.parse_args(arguments)
    try:
        if args.command == "capture":
            capture(args.repo.resolve(), args.tree)
        else:
            return 0 if accepted(args.repo.resolve(), args.commit) else 1
    except (OSError, subprocess.CalledProcessError, ValueError) as error:
        print(f"KUC full guard receipt: {error}", file=sys.stderr)
        return 1
    return 0
