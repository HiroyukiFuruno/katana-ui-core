#!/usr/bin/env python3
"""Create metadata-release evidence without executing pull-request code.

This entry point is designed for a ``pull_request_target`` workflow checked out
at the immutable PR base.  Pull-request values are locators only: the GitHub
API, immutable Git objects, and base-owned verifiers establish every binding.
"""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from trusted_metadata_admission_context import (
    ARTIFACT_KIND,
    ARTIFACT_NAME,
    DIGEST,
    METADATA_PATHS,
    SHA,
    WORKFLOW_PATH,
)
from trusted_metadata_admission_git import (
    api_run,
    authoritative_attestation,
    changed_paths,
    commit,
    ensure_head_available,
    gh_json,
    git,
    load_module,
    materialize_candidate_metadata,
    pull_request,
    pull_request_identity,
    safe_extract_base_tree,
    unexpired_artifact_id,
    write_output,
)
from trusted_metadata_admission_publication_pull_request_identity import (
    attest,
    publication_pull_request_identity,
    require_publication_tree,
    verify_publication,
)
from trusted_metadata_admission_run_checked import (
    attestation,
    parent_full_gate_binding,
    parse_time,
    require_authoritative_attestation,
    require_current_parent_binding,
    required_checks,
    run_checked,
    trusted_checks,
    trusted_run_binding,
)
from trusted_metadata_admission_verify_admission import main, verify_admission


if __name__ == "__main__":
    raise SystemExit(main())
