from __future__ import annotations
import argparse
import sys
from pathlib import Path
from ci_head_reuse_command import environment_matches, verify
from ci_head_reuse_context import RUNNERS, SOURCE_SHA, WORKFLOWS


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--repository", required=True)
    parser.add_argument("--head-sha", required=True)
    parser.add_argument("--pr-number", type=int, required=True)
    parser.add_argument("--tested-sha", required=True)
    parser.add_argument("--workflow", choices=tuple(WORKFLOWS))
    parser.add_argument("--runner", choices=RUNNERS)
    parser.add_argument("--github-output", type=Path)
    args = parser.parse_args()
    try:
        failures, evidence = verify(args.repo.resolve(), args.repository, args.head_sha, args.pr_number, args.tested_sha)
        if args.workflow or args.runner:
            if not args.workflow or not args.runner:
                raise ValueError("--workflow and --runner must be used together")
            if not failures:
                failures.extend(environment_matches(evidence, args.workflow, args.runner, args.repo.resolve()))
    except (OSError, ValueError, KeyError, TypeError) as error:
        failures = [f"reuse verification failed closed: {error}"]
    if args.github_output:
        args.github_output.open("a", encoding="utf-8").write(f"reuse={'false' if failures else 'true'}\n")
    if failures:
        print("CI head reuse rejected; execute the full product matrix: " + "; ".join(failures), file=sys.stderr)
        return 1
    print(f"CI head reuse verified: source={SOURCE_SHA} current={args.head_sha}; old source success is evidence only, not current execution")
    return 0
