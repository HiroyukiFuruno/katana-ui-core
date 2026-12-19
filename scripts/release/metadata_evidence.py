#!/usr/bin/env python3
"""Fail-closed check for a metadata-only patch release tree delta.

This helper does not create, refresh, or attest full release evidence.  Its
caller must first verify the parent full evidence (including its source SHA,
head SHA, and workflow run) independently.  A successful result only says
that the two immutable Git trees satisfy this narrow metadata-delta contract.
"""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from metadata_evidence_context import (
    LOCK_PACKAGES,
    LOCK_PATH,
    MANIFEST_PATH,
    RUNTIME_VERSION_NON_PRODUCT_PATHS,
    RUNTIME_VERSION_TOKEN,
    SEMVER,
    VERSION_PATHS,
)
from metadata_evidence_git import (
    blob,
    git,
    load_toml,
    lock_versions,
    nested_string,
    next_patch,
    normalize_lock,
    replace_nested,
    revision,
    runtime_version_effect,
    tree_blobs,
)
from metadata_evidence_metadata_only_failures import main, metadata_only_failures


if __name__ == "__main__":
    raise SystemExit(main())
