#!/usr/bin/env python3
"""Create and fail-closed verify reusable native release-binary candidates.

The candidate is built in required PR CI.  It is not a release asset: after
merge, this module verifies the producing Actions run, the merge tree, source
metadata and byte hashes before creating a release archive with the merge SHA.
"""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from native_candidate_artifacts_candidate_metadata import (
    CandidateMetadata,
    _blob,
    _candidate_binary_names,
    _command,
    _digest,
    _ensure_commit,
    _platform,
    _read_manifest,
    _sha,
    _tree,
    _version,
    _write_json,
    create_candidate,
    github_request,
)
from native_candidate_artifacts_context import (
    BINARY_NAMES,
    MANIFEST_NAME,
    REQUIRED_RUNNERS,
    SHA_RE,
    WORKFLOW_PATH,
)
from native_candidate_artifacts_repackage_candidate import _parser, main, repackage_candidate
from native_candidate_artifacts_required_string import (
    _required_string,
    _verify_jobs,
    _verify_pull_request,
    _verify_run,
    verify_candidate,
)


if __name__ == "__main__":
    raise SystemExit(main())
