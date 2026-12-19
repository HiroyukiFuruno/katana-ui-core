from __future__ import annotations
import os
import sys
from pathlib import Path
from .context import MAX_SUPPORTED_PARALLEL_BINARIES
from .run_suite import run_suite
from .runner_error import RunnerError, ensure_llvm_profile_file, parse_args, parse_artifacts, parse_metadata
from .self_test import self_test


def main() -> int:
    args = parse_args()
    if args.self_test:
        return self_test()
    if not args.artifact_json or not args.metadata_json or not args.logs_dir or not args.max_parallel_binaries or not args.test_threads:
        print("usage: run-test-binaries.py --artifact-json <path> --metadata-json <path> --logs-dir <path> --max-parallel-binaries <count> --test-threads <count>", file=sys.stderr)
        return 1
    if not 1 <= args.max_parallel_binaries <= MAX_SUPPORTED_PARALLEL_BINARIES:
        print(f"parallel binaries must be between 1 and {MAX_SUPPORTED_PARALLEL_BINARIES}", file=sys.stderr)
        return 1
    if not 1 <= args.test_threads <= 12:
        print("test threads must be between 1 and 12", file=sys.stderr)
        return 1
    try:
        ensure_llvm_profile_file(os.environ)
        allowed = parse_metadata(args.metadata_json)
        binaries = parse_artifacts(args.artifact_json, allowed)
        return run_suite(binaries, Path(args.logs_dir), args.max_parallel_binaries, args.test_threads)
    except RunnerError:
        return 1
