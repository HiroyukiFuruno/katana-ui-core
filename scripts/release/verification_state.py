#!/usr/bin/env python3
"""検査・レビュー・Git状態を対象ソースへ結び付け、古い成功による工程進行を防ぐ。"""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from verification_state_configured_executable_identity import (
    cargo_configuration_identity,
    configured_executable_identity,
    context_matches,
    environment_digest,
    local_context,
    produce,
)
from verification_state_context import (
    APPROVED_PIPELINE,
    AUDITED_WORKFLOW_READER_SOURCES,
    CONFIGURATION_PIPELINE,
    DOCUMENTATION_PIPELINE,
    ENVIRONMENT_EXECUTABLE_VARIABLES,
    ENVIRONMENT_TOOLS,
    ENVIRONMENT_VALUE_VARIABLES,
    EXCLUDED_DIGEST_PATHS,
    EXCLUDED_DIGEST_PREFIXES,
    MANIFEST_EXCLUDED_PATHS,
    METADATA_ONLY_PATHS,
    RECEIPT_RELATIVE,
    REUSABLE_WORKFLOW_PATHS,
    REVIEWED_JUSTFILE_PAIR,
    RULE_ONLY_PATHS,
    SCHEMA_VERSION,
    SCOPED_NON_PRODUCT_TESTS,
    TRUSTED_BOT,
)
from verification_state_context_digest import (
    command_output,
    configuration_results_passed,
    context_digest,
    documentation_results_passed,
    git_head,
    input_digest,
    receipt_environment_matches_context,
    relevant_path,
    reuse_staged_scoped_results,
    scoped_results_passed,
    tracked_input_manifest,
    utc_now,
    workflow_reader_sources,
    worktree_clean,
)
from verification_state_latest_review_state import (
    command_identity,
    file_identity,
    latest_review_complete,
    latest_review_state,
    live_review_flags,
    run_configuration_pipeline,
    run_documentation_pipeline,
    run_pipeline,
    run_scoped_pipeline,
    wait_for_review,
    write_receipt,
)
from verification_state_main import run_verification
from verification_state_refreshed_receipt_matches_full_gate import (
    manifest_reuse_mode,
    publication_admitted,
    refresh_documentation_receipt,
    refresh_workflow_receipt,
    refreshed_receipt_matches_full_gate,
    validate_refresh_inputs,
    workflow_source_audit_fingerprint,
)
from verification_state_review_receipt_state import (
    flatten_pages,
    gh_json,
    metadata_only_trusted_admission,
    pr_head_sha,
    review_receipt_matches,
    review_receipt_state,
    unresolved_thread_count,
    verify_metadata_attestation,
)
from verification_state_valid_manifest import (
    configuration_digest_from_manifest,
    documentation_digest_from_manifest,
    documentation_path,
    product_digest_from_manifest,
    refresh_scoped_receipt,
    refreshable_configuration_path,
    scoped_product_digest_from_manifest,
    scoped_targets,
    valid_manifest,
    workflow_path,
)
from verification_state_verify_local_receipt import (
    checkout_matches,
    local_accepted,
    merge_accepted,
    parse_args,
    requires_local_context,
    verify_local_receipt,
)


AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = "5b6ad797cc38745652767c89b9eac4db1cd04033f56c429ee45c3c01fd8b57d6"


def main() -> int:
    return run_verification(AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT)


if __name__ == "__main__":
    raise SystemExit(main())
