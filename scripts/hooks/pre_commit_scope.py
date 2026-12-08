#!/usr/bin/env python3
"""KUC pre-commit検証scopeをfail-closedで分類する。"""

import importlib.util
import json
import subprocess
import sys
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[2]
CANONICAL_ORIGINS = {
    "https://github.com/HiroyukiFuruno/katana-ui-core",
    "git@github.com:HiroyukiFuruno/katana-ui-core",
    "ssh://git@github.com/HiroyukiFuruno/katana-ui-core",
}


def output(*command: str) -> str:
    return subprocess.check_output(command, cwd=REPO_ROOT, text=True).strip()


def raw_output(*command: str) -> str:
    return subprocess.check_output(command, cwd=REPO_ROOT, text=True)


def is_canonical_release_repository() -> bool:
    try:
        branch = output("git", "branch", "--show-current")
        origin = output("git", "remote", "get-url", "origin")
    except subprocess.CalledProcessError:
        return False
    return branch.startswith("release/") and origin.removesuffix(".git") in CANONICAL_ORIGINS


def has_only_staged_changes() -> bool:
    try:
        status = raw_output("git", "status", "--porcelain")
    except subprocess.CalledProcessError:
        return False
    return bool(status) and all(len(line) >= 3 and line[1] == " " for line in status.splitlines())


def staged_receipt_is_accepted() -> bool:
    try:
        source = REPO_ROOT / "scripts" / "release" / "verification_state.py"
        spec = importlib.util.spec_from_file_location("verification_state", source)
        if spec is None or spec.loader is None:
            return False
        state = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(state)
        receipt = state.RECEIPT_RELATIVE.as_posix()
        payload = json.loads(output("git", "show", f":{receipt}"))
        pipeline = payload.get("pipeline") if isinstance(payload, dict) else None
        pipeline_passed = (
            isinstance(pipeline, list) and len(pipeline) == 1 and isinstance(pipeline[0], dict)
            and pipeline[0].get("name") == state.APPROVED_PIPELINE[0]
            and pipeline[0].get("command") == list(state.APPROVED_PIPELINE[1])
            and type(pipeline[0].get("exit_code")) is int and pipeline[0]["exit_code"] == 0
        )
        return isinstance(payload, dict) and pipeline_passed and state.refreshed_receipt_matches_full_gate(
            payload, state.tracked_input_manifest(REPO_ROOT)
        )
    except (OSError, subprocess.CalledProcessError, json.JSONDecodeError):
        return False


def scope() -> str:
    """indexとworktreeが厳密に一致しなければfullを返す。"""
    if not has_only_staged_changes():
        return "full"
    try:
        staged = output("git", "diff", "--cached", "--name-only")
    except subprocess.CalledProcessError:
        return "full"
    if staged == "ci/local-verification.json" and is_canonical_release_repository() and staged_receipt_is_accepted():
        return "receipt"
    try:
        classified = output("python3", "scripts/release/validation_scope.py", "--staged")
    except subprocess.CalledProcessError:
        return "full"
    if classified == "documentation":
        return "documentation"
    return "automation" if classified == "automation" and is_canonical_release_repository() else "full"


def main() -> int:
    if len(sys.argv) == 1:
        print(scope())
        return 0
    if len(sys.argv) == 3 and sys.argv[1] == "--assert":
        actual = scope()
        if actual == sys.argv[2]:
            return 0
        print(f"KUC guardrails: expected staged scope '{sys.argv[2]}', got '{actual}'.", file=sys.stderr)
        return 1
    print("usage: pre_commit_scope.py [--assert <scope>]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
