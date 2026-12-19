from __future__ import annotations
import argparse
import subprocess
import sys
from check_scoped_validation_changed_paths import (
    changed_paths,
    proof_environment,
    selected_tests,
    staged_input_snapshot,
    write_staged_proof,
)
from check_scoped_validation_context import DOCUMENTATION_COMMANDS, ROOT, TESTS_BY_CHANGED_PATH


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
