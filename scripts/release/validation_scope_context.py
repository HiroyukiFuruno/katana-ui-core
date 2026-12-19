from __future__ import annotations
import re


SCOPED_TESTS_BY_SOURCE: dict[str, tuple[str, ...]] = {
    "ci/local-verification.json": ("scripts/test_verification_state.py",),
    "CHANGELOG.md": ("scripts/assert-kuc-release-readiness.py",),
    ".githooks/pre-commit": ("scripts/test_hook_policy.py",),
    ".githooks/pre-push": ("scripts/test_hook_policy.py",),
    ".github/workflows/test-and-build.yml": ("scripts/test_pr_ci_full_gate.py",),
    ".github/workflows/native-ime-contract.yml": ("scripts/test_native_ime_contract_ci.py",),
    ".github/workflows/release.yml": (
        "scripts/test_assert_v070_recovery.py",
        "scripts/test_publication_admission.py",
    ),
    ".github/workflows/release-preflight.yml": ("scripts/test_coverage_ci_storage.py",),
    ".github/workflows/coverage-performance-probe.yml": ("scripts/test_strict_coverage_measure.py",),
    ".github/workflows/metadata-attestation-admission.yml": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    "docs/release.md": ("scripts/assert-kuc-release-readiness.py",),
    "Justfile": (
        "scripts/test_assert_v070_recovery.py",
        "scripts/test_native_ime_contract_ci.py",
        "scripts/test_release_validation_scope.py",
        "scripts/test_scoped_ci_contract.py",
    ),
    "scripts/release/assert-full-gate-admission.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/release/assert-v070-recovery.py": ("scripts/test_assert_v070_recovery.py",),
    "scripts/release/assert-publication-admission.py": ("scripts/test_publication_admission.py",),
    "scripts/release/ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/release/check-scoped-validation.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/release/ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/test_ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/release/package-native-ime-tools.py": ("scripts/test_package_native_ime_tools.py",),
    "scripts/release/validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/coverage/measure-strict-coverage.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/test_metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/release/metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_strict_coverage_measure.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/verification_state.py": (
        "scripts/test_verification_state.py",
        "scripts/test_receipt_refresh.py",
        "scripts/test_receipt_refresh_subprocess.py",
        "scripts/test_review_admission_wait.py",
    ),
    "scripts/hooks/kuc-hook-dispatcher.sh": ("scripts/test_hook_policy.py",),
    "scripts/hooks/pre_commit_scope.py": ("scripts/test_hook_policy.py",),
    "scripts/test_hook_policy.py": ("scripts/test_hook_policy.py",),
    "scripts/test_kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-kuc-release-readiness.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/test_release_readiness_routing.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-strict-coverage-lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/test_assert_strict_coverage_lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/run-strict-coverage.sh": ("scripts/test_strict_coverage_measure.py", "scripts/test_coverage_xvfb.py"),
    "scripts/release/metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/release/trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    "scripts/release/scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py",),
    "scripts/test_trusted_metadata_verification.py": ("scripts/test_trusted_metadata_verification.py",),
    "scripts/release/verify-reusable-release-evidence.py": (
        "scripts/test_verify_reusable_release_evidence.py",
    ),
    "scripts/test_ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/test_coverage_ci_storage.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/test_assert_v070_recovery.py": ("scripts/test_assert_v070_recovery.py",),
    "scripts/test_package_native_ime_tools.py": ("scripts/test_package_native_ime_tools.py",),
    "scripts/test_native_ime_contract_ci.py": ("scripts/test_native_ime_contract_ci.py",),
    "scripts/test_pr_ci_full_gate.py": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/test_publication_admission.py": ("scripts/test_publication_admission.py",),
    "scripts/test_receipt_refresh.py": ("scripts/test_receipt_refresh.py",),
    "scripts/test_receipt_refresh_subprocess.py": ("scripts/test_receipt_refresh_subprocess.py",),
    "scripts/test_release_validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/test_review_admission_wait.py": ("scripts/test_review_admission_wait.py",),
    "scripts/test_scoped_ci_contract.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/test_verification_state.py": ("scripts/test_verification_state.py",),
    "scripts/test_verify_reusable_release_evidence.py": ("scripts/test_verify_reusable_release_evidence.py",),
}
AUTOMATION_FILES = frozenset(SCOPED_TESTS_BY_SOURCE)
DOCUMENTATION_ROOT_FILES = frozenset({"README.md", "README.ja.md", "CONTRIBUTING.md", "CONTRIBUTING.ja.md", "AGENTS.md"})
DOCUMENTATION_PROSE_FILES = frozenset({
    "docs/guide.md", "docs/directory-structure.md", "docs/selection-dialogs.md",
    "docs/ui-selection-snapshots.md", "docs/context-menu-enabled-resolver.md",
    "docs/live-unicode-observation.md", "docs/tab-strip-host-proposals.md",
    "docs/tab-strip-and-query-policies.md", "openspec/changes/README.md", "openspec/specs/README.md",
})
DOCUMENTATION_OPENSPEC = re.compile(
    r"openspec/(?:specs/[A-Za-z0-9_-]+/spec\.md|"
    r"changes/(?:archive/)?[A-Za-z0-9_-]+/(?:proposal\.md|design\.md|tasks\.md|specs/[A-Za-z0-9_-]+/spec\.md))"
)
SHA = re.compile(r"[0-9a-f]{40}")
REVIEWED_JUSTFILE_PAIR = (
    "37d6a9e81826a7578a14f424a9a2b110827661113081f8f557cec5a07bb975e4",
    "d67fd67676c9e843d8cedaacd5d22e19879650b13426d61660585028b0b50129",
)
REVIEWED_READINESS_PAIR = (
    "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5",
    "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac",
)
JUSTFILE_TEST_ADDITION = re.compile(
    r"^\+    python3 scripts/test_(?:native_ime_contract_ci|assert_v070_recovery|release_validation_scope|scoped_ci_contract)\.py$"
)
RELEASE_METADATA_PATHS = frozenset({"Cargo.toml", "Cargo.lock"})
RELEASE_METADATA_LOCK_PACKAGES = frozenset({
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
})
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
