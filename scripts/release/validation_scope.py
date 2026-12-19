#!/usr/bin/env python3
"""Fail-closed classifier for non-product recovery PR validation."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from validation_scope_context import (
    AUTOMATION_FILES,
    DOCUMENTATION_OPENSPEC,
    DOCUMENTATION_PROSE_FILES,
    DOCUMENTATION_ROOT_FILES,
    JUSTFILE_TEST_ADDITION,
    RELEASE_METADATA_LOCK_PACKAGES,
    RELEASE_METADATA_PATHS,
    REVIEWED_JUSTFILE_PAIR,
    REVIEWED_READINESS_PAIR,
    SCOPED_TESTS_BY_SOURCE,
    SEMVER,
    SHA,
)
from validation_scope_release_metadata_change_is_scoped import (
    main,
    release_metadata_change_is_scoped,
    scope,
    scope_from_raw,
    staged_scope,
)
from validation_scope_reviewed_justfile_pair import (
    documentation_path,
    git_file_at_revision,
    justfile_change_is_scoped,
    lock_versions,
    next_patch_version,
    parsed_raw,
    readiness_change_is_scoped,
    release_metadata_contents_are_scoped,
    reviewed_justfile_pair,
    staged_justfile_change_is_scoped,
    workspace_versions,
)


if __name__ == "__main__":
    raise SystemExit(main())
