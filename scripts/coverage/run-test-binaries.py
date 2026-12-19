#!/usr/bin/env python3
from __future__ import annotations
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from run_test_binaries_support.context import (
    ALLOWED_PACKAGES,
    HIGH_COST_EXECUTABLE_PREFIXES,
    MAX_SUPPORTED_PARALLEL_BINARIES,
    MEDIUM_COST_EXECUTABLE_PREFIXES,
)
from run_test_binaries_support.main import main
from run_test_binaries_support.run_binary import emit_failures, is_storybook, run_binary, schedule_batches
from run_test_binaries_support.run_suite import parse_max_active, run_case, run_suite, write_binary
from run_test_binaries_support.runner_error import (
    RunnerError,
    ensure_llvm_profile_file,
    fail,
    parse_args,
    parse_artifacts,
    parse_metadata,
    read_json,
)
from run_test_binaries_support.self_test import self_test


if __name__ == "__main__":
    raise SystemExit(main())
