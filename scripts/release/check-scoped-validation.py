#!/usr/bin/env python3
"""Run the non-product validation contract without invoking Cargo."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from check_scoped_validation_changed_paths import (
    changed_paths,
    command_output,
    proof_environment,
    proof_path,
    selected_tests,
    staged_input_snapshot,
    write_staged_proof,
)
from check_scoped_validation_context import (
    DOCUMENTATION_COMMANDS,
    ROOT,
    SCOPE_TESTS,
    STAGED_PROOF_RELATIVE,
    TESTS_BY_CHANGED_PATH,
    WINDOWS_UNSUPPORTED_TESTS,
)
from check_scoped_validation_main import main


if __name__ == "__main__":
    raise SystemExit(main())
