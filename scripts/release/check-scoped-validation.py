#!/usr/bin/env python3
"""Run the non-product validation contract without invoking Cargo."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

from validation_scope import SCOPED_TESTS_BY_SOURCE


ROOT = Path(__file__).resolve().parents[2]
SCOPE_TESTS = (
    "scripts/test_release_validation_scope.py",
    "scripts/test_scoped_ci_contract.py",
)
TESTS_BY_CHANGED_PATH = SCOPED_TESTS_BY_SOURCE
WINDOWS_UNSUPPORTED_TESTS = frozenset({
    "scripts/test_hook_policy.py",
    "scripts/test_receipt_refresh_subprocess.py",
})
DOCUMENTATION_COMMANDS = (
    "scripts/assert-kuc-guardrails.py",
    "scripts/assert-kuc-release-readiness.py",
    "scripts/assert-root-plan-task-drift.py",
)


def changed_paths(base: str | None, head: str | None, staged: bool) -> set[str]:
    arguments = ["git", "diff", "--name-only", "--no-renames"]
    if staged:
        arguments.append("--cached")
    else:
        if base is None or head is None:
            raise ValueError("scoped validation requires --staged or both --base and --head")
        arguments.extend((base, head))
    result = subprocess.run(
        [*arguments, "--"],
        cwd=ROOT,
        text=True,
        check=True,
        capture_output=True,
    )
    return {line for line in result.stdout.splitlines() if line}


def selected_tests(changed: set[str], platform: str | None = None) -> tuple[str, ...]:
    selected = (*SCOPE_TESTS, *(test for path in sorted(changed) for test in TESTS_BY_CHANGED_PATH[path]))
    if (platform or sys.platform).startswith("win"):
        selected = tuple(test for test in selected if test not in WINDOWS_UNSUPPORTED_TESTS)
    return tuple(dict.fromkeys(selected))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base")
    parser.add_argument("--head")
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--documentation", action="store_true")
    args = parser.parse_args()
    if args.documentation:
        if args.staged or args.base is not None or args.head is not None:
            parser.error("--documentation cannot be combined with --staged, --base, or --head")
        for relative in DOCUMENTATION_COMMANDS:
            result = subprocess.run([sys.executable, str(ROOT / relative)], cwd=ROOT, check=False)
            if result.returncode:
                return result.returncode
        return 0
    if args.staged and (args.base is not None or args.head is not None):
        parser.error("--staged cannot be combined with --base or --head")
    if not args.staged and (args.base is None or args.head is None):
        parser.error("scoped validation requires --staged or both --base and --head")
    changed = changed_paths(args.base, args.head, args.staged)
    unknown = changed - TESTS_BY_CHANGED_PATH.keys()
    if unknown:
        print(f"scoped validation has no mapped test: {sorted(unknown)}", file=sys.stderr)
        return 1
    for relative in selected_tests(changed):
        if not (ROOT / relative).is_file():
            print(f"scoped validation test is missing: {relative}", file=sys.stderr)
            return 1
        result = subprocess.run([sys.executable, str(ROOT / relative)], cwd=ROOT, check=False)
        if result.returncode:
            return result.returncode
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
