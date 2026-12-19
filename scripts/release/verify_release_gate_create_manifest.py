from __future__ import annotations
import argparse
import os
import sys
from pathlib import Path
from verify_release_gate_context import SCHEMA_VERSION, SHA_RE
from verify_release_gate_utc_now import (
    complete_gate,
    manifest_failures,
    read_json,
    start_gate,
    write_json,
)


def create_manifest(output: Path, sha: str, unresolved: int, preflight_status: str) -> int:
    if not SHA_RE.fullmatch(sha):
        print("manifest sha is malformed", file=sys.stderr)
        return 1
    if unresolved < 0:
        print("unresolved review thread count must be non-negative", file=sys.stderr)
        return 1
    write_json(
        output,
        {
            "schema_version": SCHEMA_VERSION,
            "sha": sha,
            "review_threads": {"unresolved": unresolved},
            "preflight": {"status": preflight_status, "sha": sha},
        },
    )
    return 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, help="input release gate manifest")
    parser.add_argument("--expected-sha", default=os.environ.get("GITHUB_SHA"))
    parser.add_argument("--phase", choices=("start", "complete"))
    parser.add_argument("--state-input", type=Path)
    parser.add_argument("--state-output", type=Path)
    parser.add_argument("--result", choices=("passed", "failed"), default="passed")
    parser.add_argument("--write-manifest", type=Path)
    parser.add_argument("--sha")
    parser.add_argument("--unresolved-review-threads", type=int, default=0)
    parser.add_argument("--preflight-status", default="passed")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args.write_manifest:
        if not args.sha:
            print("--sha is required with --write-manifest", file=sys.stderr)
            return 2
        return create_manifest(args.write_manifest, args.sha, args.unresolved_review_threads, args.preflight_status)
    if not args.manifest or not args.expected_sha or not args.phase or not args.state_output:
        print("--manifest, --expected-sha, --phase, and --state-output are required", file=sys.stderr)
        return 2
    if args.phase == "start":
        return start_gate(args.manifest, args.expected_sha, args.state_output)
    if not args.state_input:
        print("--state-input is required for complete phase", file=sys.stderr)
        return 2
    failures = manifest_failures(read_json(args.manifest), args.expected_sha)
    if failures:
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    return complete_gate(args.state_input, args.expected_sha, args.result, args.state_output)
