#!/usr/bin/env python3
"""Fail-closed evidence pipeline for a metadata-only patch release.

The parent full-gate proof, candidate PR run, and publication tree are each
bound to immutable commits.  Inputs supplied by the caller are locators only;
workflow runs and artifacts are always read back from the GitHub API.
"""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from metadata_pipeline_attest import attest, main, verify_publication
from metadata_pipeline_context import (
    ARTIFACT_NAME,
    LOCK_PACKAGES,
    METADATA_ARTIFACT_NAME,
    METADATA_ONLY_PATHS,
    PARENT_WORKFLOW,
    SHA,
)
from metadata_pipeline_load_module import (
    api_run,
    authoritative_current_attestation,
    commit,
    download_parent_evidence,
    download_run_json_artifact,
    ensure_commit_available,
    gh_json,
    git,
    load_module,
    parent_run_ids,
    require_authoritative_attestation,
    trusted_run,
    unexpired_artifact_id,
)
from metadata_pipeline_parent_evidence import (
    parent_evidence,
    require_ancestor,
    require_attestation_candidate,
    require_merge_first_parent,
    require_publication_tree,
    run_checks,
)
from metadata_pipeline_replace_once import (
    batch_blob_contents,
    checkout_version,
    normalized_blob,
    parent_source_matches_base,
    replace_once,
    select_unique_parent_proof,
    semantic_digest,
)


if __name__ == "__main__":
    raise SystemExit(main())
