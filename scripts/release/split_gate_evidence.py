#!/usr/bin/env python3
"""Combine source-bound coverage and noncoverage runner evidence safely."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from split_gate_evidence_context import (
    COMMON_ENVIRONMENT_FIELDS,
    COVERAGE_ENVIRONMENT_FIELDS,
    EVIDENCE,
    EVIDENCE_MODULE_PATH,
    FINAL_SCHEMA_VERSION,
    KIND,
    NONCOVERAGE_ENVIRONMENT_FIELDS,
    REPO,
    SCHEMA_VERSION,
    SHA,
    SPEC,
)
from split_gate_evidence_identity import (
    _identity,
    _positive_decimal,
    _read,
    _sha,
    _validate_intermediate,
    common_environment_identity,
    current_checkout_sha,
    intermediate,
    noncoverage_environment_identity,
)
from split_gate_evidence_merge import main, merge


if __name__ == "__main__":
    raise SystemExit(main())
