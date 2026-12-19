from __future__ import annotations
from pathlib import Path


SCHEMA_VERSION = 4
REVIEWED_JUSTFILE_PAIR = (
    "37d6a9e81826a7578a14f424a9a2b110827661113081f8f557cec5a07bb975e4",
    "d67fd67676c9e843d8cedaacd5d22e19879650b13426d61660585028b0b50129",
)
RECEIPT_RELATIVE = Path("ci/local-verification.json")
TRUSTED_BOT = "chatgpt-codex-connector[bot]"
APPROVED_PIPELINE = ("local-verification-pipeline", ("rtk", "proxy", "just", "local-verification-pipeline"))
EXCLUDED_DIGEST_PATHS = frozenset({"ci/local-verification.json"})
EXCLUDED_DIGEST_PREFIXES = ("docs/", "tmp/")
MANIFEST_EXCLUDED_PATHS = frozenset({"ci/local-verification.json"})
METADATA_ONLY_PATHS = frozenset({"Cargo.toml", "Cargo.lock"})
RULE_ONLY_PATHS = frozenset({"AGENTS.md"})
REUSABLE_WORKFLOW_PATHS = frozenset({
    ".github/workflows/native-ime-contract.yml",
    ".github/workflows/release-preflight.yml",
    ".github/workflows/release-publish-retry.yml",
    ".github/workflows/release.yml",
    ".github/workflows/test-and-build.yml",
})
SCOPED_NON_PRODUCT_TESTS = {
    "Justfile": ("scripts/test_hook_policy.py", "scripts/test_kuc_guardrails.py", "scripts/test_release_validation_scope.py"),
    "scripts/assert-strict-coverage-lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/test_assert_strict_coverage_lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/run-strict-coverage.sh": ("scripts/test_strict_coverage_measure.py", "scripts/test_coverage_xvfb.py"),
    "scripts/release/metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py",),
    "scripts/test_trusted_metadata_verification.py": ("scripts/test_trusted_metadata_verification.py",),
    ".githooks/pre-commit": ("scripts/test_hook_policy.py",),
    ".githooks/pre-push": ("scripts/test_hook_policy.py",),
    "scripts/hooks/pre_commit_scope.py": ("scripts/test_hook_policy.py",),
    ".github/workflows/native-ime-contract.yml": ("scripts/test_native_ime_contract_ci.py",),
    ".github/workflows/coverage-performance-probe.yml": ("scripts/test_strict_coverage_measure.py",),
    ".github/workflows/metadata-attestation-admission.yml": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    ".github/workflows/release-preflight.yml": ("scripts/test_coverage_ci_storage.py",),
    ".github/workflows/test-and-build.yml": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/release/check-scoped-validation.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/release/ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/test_ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/release/ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/test_ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/release/assert-full-gate-admission.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/release/validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/coverage/measure-strict-coverage.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/test_metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/release/metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/release/scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_strict_coverage_measure.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/test_coverage_ci_storage.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/test_pr_ci_full_gate.py": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/release/verification_state.py": (
        "scripts/test_verification_state.py", "scripts/test_receipt_refresh.py",
        "scripts/test_receipt_refresh_subprocess.py", "scripts/test_review_admission_wait.py",
    ),
    "scripts/test_release_validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/test_scoped_ci_contract.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/test_verification_state.py": ("scripts/test_verification_state.py",),
    "scripts/test_receipt_refresh.py": ("scripts/test_receipt_refresh.py",),
    "scripts/test_receipt_refresh_subprocess.py": ("scripts/test_receipt_refresh_subprocess.py",),
    "scripts/test_review_admission_wait.py": ("scripts/test_review_admission_wait.py",),
    "scripts/test_hook_policy.py": ("scripts/test_hook_policy.py",),
    "scripts/test_kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-kuc-release-readiness.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/test_release_readiness_routing.py": ("scripts/test_release_readiness_routing.py",),
}
AUDITED_WORKFLOW_READER_SOURCES = frozenset({
    "scripts/cases_coverage_ci_storage/context.py",
    "scripts/cases_coverage_ci_storage/full_gate_admission_binds_scoped_checkout_to_pr_head.py",
    "scripts/cases_native_candidate_artifacts/set_up.py",
    "scripts/cases_native_candidate_artifacts/verify_rejects_recorded_tree_that_is_not_the_tested_sha_tree.py",
    "scripts/cases_pr_ci_full_gate/context.py",
    "scripts/cases_pr_ci_full_gate/release_documents_use_verified_just_entrypoints.py",
    "scripts/cases_receipt_refresh/configuration_pipeline_covers_every_workflow_reading_local_guard.py",
    "scripts/cases_receipt_refresh/only_reviewed_readiness_change_can_reuse_product_evidence.py",
    "scripts/cases_receipt_refresh_subprocess/agents_rule_change_runs_documentation_check_without_product_pipeline.py",
    "scripts/cases_receipt_refresh_subprocess/enter.py",
    "scripts/cases_receipt_refresh_subprocess/product_change_then_full_proof_allows_workflow_only_refresh.py",
    "scripts/cases_receipt_refresh_subprocess/set_fixture_audit_fingerprint.py",
    "scripts/cases_release_validation_scope/full_guard_receipt_hook_sources_require_full_validation.py",
    "scripts/cases_release_validation_scope/only_reviewed_readiness_change_is_scoped.py",
    "scripts/cases_strict_coverage_measure/context.py",
    "scripts/cases_trusted_metadata_verification/set_up.py",
    "scripts/cases_verification_state/merge_requires_true_ci_result.py",
    "scripts/guardrail_cases/linux_environment.py",
    "scripts/guardrail_cases/publishing.py",
    "scripts/guardrail_cases/release_workflow.py",
    "scripts/kuc_release_readiness_support/justfile_storybook_command_self_test_file.py",
    "scripts/kuc_release_readiness_support/justfile_test_scope_failures.py",
    "scripts/release/ci_head_reuse_context.py",
    "scripts/release/ci_verification_state.py",
    "scripts/release/metadata_attestation.py",
    "scripts/release/metadata_pipeline_context.py",
    "scripts/release/native_candidate_artifacts_context.py",
    "scripts/release/trusted_metadata_admission_context.py",
    "scripts/release/validation_scope_context.py",
    "scripts/release/verification_state_context.py",
    "scripts/release/verification_state_context_digest.py",
    "scripts/release/verification_state_review_receipt_state.py",
    "scripts/release/verify_reusable_release_evidence_context.py",
    "scripts/test_assert_v070_recovery.py",
    "scripts/test_ci_head_reuse.py",
    "scripts/test_ci_verification_state.py",
    "scripts/test_metadata_attestation.py",
    "scripts/test_native_ime_contract_ci.py",
    "scripts/test_publication_admission.py",
    "scripts/test_scoped_ci_contract.py",
    "scripts/test_split_gate_evidence.py",
    "scripts/test_trusted_metadata_admission.py",
    "scripts/test_verify_reusable_release_evidence.py",
})
CONFIGURATION_PIPELINE = (
    ("ci-head-reuse", ("scripts/test_ci_head_reuse.py",)),
    ("metadata-attestation", ("scripts/test_metadata_attestation.py",)),
    ("strict-coverage-measure", ("scripts/test_strict_coverage_measure.py",)),
    ("publication-admission", ("scripts/test_publication_admission.py",)),
    ("scope-receipt", ("scripts/test_scope_receipt.py",)),
    ("pr-ci-full-gate", ("scripts/test_pr_ci_full_gate.py",)),
    ("coverage-ci-storage", ("scripts/test_coverage_ci_storage.py",)),
    ("reusable-evidence", ("scripts/test_verify_reusable_release_evidence.py",)),
    ("guardrails", ("scripts/test_kuc_guardrails.py",)),
    ("ci-verification-state", ("scripts/test_ci_verification_state.py",)),
    ("release-readiness-self-test", ("scripts/assert-kuc-release-readiness.py", "--self-test")),
    ("release-readiness", ("scripts/assert-kuc-release-readiness.py",)),
)
DOCUMENTATION_PIPELINE = (
    ("documentation-guardrails", ("scripts/assert-kuc-guardrails.py",)),
    ("release-readiness", ("scripts/assert-kuc-release-readiness.py",)),
    ("root-plan-task-drift", ("scripts/assert-root-plan-task-drift.py",)),
)
ENVIRONMENT_TOOLS = ("rtk", "just", "cargo", "rustc")
ENVIRONMENT_EXECUTABLE_VARIABLES = (
    "RUSTC",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC",
    "CARGO_BUILD_RUSTC_WRAPPER",
)
ENVIRONMENT_VALUE_VARIABLES = (
    "CARGO_HOME",
    "CARGO_TARGET_DIR",
    "CARGO_BUILD_JOBS",
    "CARGO_BUILD_TARGET",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTUP_TOOLCHAIN",
)
