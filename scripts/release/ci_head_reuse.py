#!/usr/bin/env python3
"""Fail closed before reusing successful full CI for an unchanged product tree."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from ci_head_reuse_command import (
    changed_paths,
    command,
    environment_from_log,
    environment_matches,
    github,
    reviewed_readiness_script_pair,
    successful_jobs,
    verify,
)
from ci_head_reuse_context import (
    ALLOWLIST,
    READINESS_SCRIPT,
    REVIEWED_READINESS_SCRIPT_PAIR,
    RUNNERS,
    SOURCE_SHA,
    WORKFLOWS,
)
from ci_head_reuse_main import main


if __name__ == "__main__":
    raise SystemExit(main())
