#!/usr/bin/env python3
"""Validate and record the SHA-bound release-gate preconditions."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from verify_release_gate_context import SCHEMA_VERSION, SHA_RE
from verify_release_gate_create_manifest import create_manifest, main, parse_args
from verify_release_gate_utc_now import (
    complete_gate,
    elapsed_seconds,
    manifest_failures,
    read_json,
    start_gate,
    state_failures,
    utc_now,
    write_json,
)


if __name__ == "__main__":
    raise SystemExit(main())
