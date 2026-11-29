#!/usr/bin/env python3
"""Run the non-product validation contract without invoking Cargo."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from validation_scope import SCOPED_TESTS_BY_SOURCE
from verification_state import context_digest, local_context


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
STAGED_PROOF_RELATIVE = Path("kuc-scoped-validation/staged-proof-v1.json")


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


def command_output(repo: Path, *arguments: str, strip: bool = True) -> str:
    value = subprocess.check_output(["git", *arguments], cwd=repo, text=True)
    return value.strip() if strip else value


def staged_input_snapshot(repo: Path) -> dict[str, object]:
    status = command_output(repo, "status", "--porcelain=v1", "--untracked-files=all", strip=False)
    rows = [line for line in status.splitlines() if line]
    if any(len(line) < 3 or line.startswith("??") or line[1] != " " for line in rows):
        raise ValueError("staged proof requires no unstaged or untracked inputs")
    return {
        "head": command_output(repo, "rev-parse", "HEAD"),
        "staged_tree": command_output(repo, "write-tree"),
        "changed_paths": sorted(command_output(repo, "diff", "--cached", "--name-only", "--no-renames").splitlines()),
    }


def proof_environment(repo: Path) -> tuple[dict[str, object], str] | None:
    """Use the release receipt's executable and Cargo-configuration identity."""
    try:
        context = local_context(repo)
        digest = context_digest(context)
    except (OSError, ValueError, subprocess.CalledProcessError):
        return None
    return (context, digest) if digest is not None else None


def proof_path(repo: Path) -> Path:
    common = command_output(repo, "rev-parse", "--git-common-dir")
    directory = Path(common)
    if not directory.is_absolute():
        directory = repo / directory
    return directory.resolve() / STAGED_PROOF_RELATIVE


def write_staged_proof(
    repo: Path,
    before: dict[str, object],
    environment: tuple[dict[str, object], str],
    changed: set[str],
    targets: tuple[str, ...],
    results: list[dict[str, object]],
) -> Path | None:
    """Atomically preserve a success only for the exact staged Git inputs."""
    if before["changed_paths"] != sorted(changed):
        raise ValueError("staged proof changed paths do not match the staged tree")
    if len(results) != len(targets) or any(
        result != {"command": ["python3", target], "exit_code": 0}
        for result, target in zip(results, targets, strict=True)
    ):
        raise ValueError("staged proof requires every selected test to succeed")
    if proof_environment(repo) != environment:
        return None
    payload = {
        "schema_version": 1,
        **before,
        "targets": list(targets),
        "results": results,
        "local_context": environment[0],
        "environment_digest": environment[1],
    }
    destination = proof_path(repo)
    destination.parent.mkdir(parents=True, exist_ok=True)
    descriptor, temporary = tempfile.mkstemp(prefix=".staged-proof-", dir=destination.parent)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as output:
            json.dump(payload, output, sort_keys=True)
            output.write("\n")
            output.flush()
            os.fsync(output.fileno())
        if staged_input_snapshot(repo) != before:
            raise ValueError("staged inputs changed while scoped tests were running")
        os.replace(temporary, destination)
        if os.name != "nt":
            directory = os.open(destination.parent, os.O_RDONLY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
    except BaseException:
        Path(temporary).unlink(missing_ok=True)
        raise
    return destination


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base")
    parser.add_argument("--head")
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--documentation", action="store_true")
    parser.add_argument("--write-staged-proof", action="store_true")
    args = parser.parse_args()
    if args.documentation:
        if args.staged or args.base is not None or args.head is not None or args.write_staged_proof:
            parser.error("--documentation cannot be combined with --staged, --base, --head, or --write-staged-proof")
        for relative in DOCUMENTATION_COMMANDS:
            result = subprocess.run([sys.executable, str(ROOT / relative)], cwd=ROOT, check=False)
            if result.returncode:
                return result.returncode
        return 0
    if args.staged and (args.base is not None or args.head is not None):
        parser.error("--staged cannot be combined with --base or --head")
    if args.write_staged_proof and not args.staged:
        parser.error("--write-staged-proof requires --staged")
    if not args.staged and (args.base is None or args.head is None):
        parser.error("scoped validation requires --staged or both --base and --head")
    changed = changed_paths(args.base, args.head, args.staged)
    unknown = changed - TESTS_BY_CHANGED_PATH.keys()
    if unknown:
        print(f"scoped validation has no mapped test: {sorted(unknown)}", file=sys.stderr)
        return 1
    before = staged_input_snapshot(ROOT) if args.write_staged_proof else None
    environment = proof_environment(ROOT) if args.write_staged_proof else None
    if before is not None and before["changed_paths"] != sorted(changed):
        print("scoped validation proof failed: changed paths do not match the staged tree", file=sys.stderr)
        return 1
    targets = selected_tests(changed)
    results: list[dict[str, object]] = []
    for relative in targets:
        if not (ROOT / relative).is_file():
            print(f"scoped validation test is missing: {relative}", file=sys.stderr)
            return 1
        result = subprocess.run([sys.executable, str(ROOT / relative)], cwd=ROOT, check=False)
        if result.returncode:
            return result.returncode
        results.append({"command": ["python3", relative], "exit_code": 0})
    if args.write_staged_proof:
        try:
            assert before is not None
            if environment is None:
                print("scoped validation proof unavailable: environment identity could not be captured", file=sys.stderr)
                return 0
            proof = write_staged_proof(ROOT, before, environment, changed, targets, results)
        except (OSError, ValueError, subprocess.CalledProcessError) as error:
            print(f"scoped validation proof failed: {error}", file=sys.stderr)
            return 1
        if proof is None:
            print("scoped validation proof unavailable: environment changed or could not be captured", file=sys.stderr)
            return 0
        print(f"scoped validation proof recorded: {proof}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
