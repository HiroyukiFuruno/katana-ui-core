#!/usr/bin/env python3
from __future__ import annotations
from storybook_compute_audit_support.context import AUDIT_JSON, DEFAULT_BINARY, KNOWN_EVIDENCE, MANIFEST, ROOT
from storybook_compute_audit_support.main import main
from storybook_compute_audit_support.parse_args import (
    failed_scenario_label,
    image_stats,
    known_evidence_status,
    load_json,
    manifest_manual_acceptance_pending,
    manifest_pages,
    page_has_passed_kind,
    parse_args,
    read_png_header,
    required_operations,
    resolve_under_root,
    run_snapshot,
    scenario_index,
    snapshot_changed,
)


"""Compute-driven final audit for the 77 KUC Storybook pages."""

if __name__ == "__main__":
    raise SystemExit(main())
