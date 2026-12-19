#!/usr/bin/env python3
"""Bind a successful local full guard to the exact tree that it validated."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from full_guard_receipt_accepted import accepted, main
from full_guard_receipt_command_output import (
    capture,
    cargo_configuration_identity,
    checkout_is_clean,
    command_output,
    commit_tree,
    environment_identity,
    environment_variables,
    index_tree,
    now_seconds,
    receipt_path,
    receipt_payload,
    staged_worktree_is_clean,
    tool_identity,
)
from full_guard_receipt_context import (
    COMMAND,
    ENVIRONMENT_EXACT_NAMES,
    ENVIRONMENT_PREFIXES,
    MAX_AGE_SECONDS,
    RECEIPT_IGNORED_ENVIRONMENT,
    SCHEMA_VERSION,
    SCOPE,
    TREE,
)


if __name__ == "__main__":
    raise SystemExit(main())
