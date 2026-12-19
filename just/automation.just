# Install shared KatanA AST lint CLI from crates.io
ast-lint-install:
    {{CARGO}} install katana-ast-lint --version {{KAL_VERSION}} --locked --force

# Run shared KatanA Rust syntax checks
ast-lint:
    python3 scripts/hooks/file_length.py --all
    python3 scripts/assert-storybook-ui-harness.py
    kal check
    python3 scripts/assert-runtime-macro-length.py
    python3 scripts/test-kal-length-gate.py
    python3 scripts/assert-kuc-state-ownership.py
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/assert-storybook-page-layout.py
    python3 scripts/test_assert_storybook_page_layout.py

# scoped変更でもKUC guard実体とscopeを独立して検証する。
kuc-guardrails-automation:
    python3 scripts/hooks/pre_commit_scope.py --assert automation
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/release/check-scoped-validation.py --staged --write-staged-proof

kuc-guardrails-documentation:
    python3 scripts/hooks/pre_commit_scope.py --assert documentation
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/release/check-scoped-validation.py --documentation
    python3 scripts/hooks/docs_scope.py validate --staged

kuc-guardrails-receipt:
    python3 scripts/hooks/pre_commit_scope.py --assert receipt
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py

_test-verification-state:
    python3 scripts/test_verify_release_target.py
    python3 scripts/test_verify_release_gate.py
    python3 scripts/test_verification_state.py
    python3 scripts/test_review_admission_wait.py
    python3 scripts/test_receipt_refresh.py
    python3 scripts/test_receipt_refresh_subprocess.py
    python3 scripts/test_ci_verification_state.py
    python3 scripts/test_pr_ci_full_gate.py

_test-ui-harness:
    python3 scripts/test_storybook_ui_harness.py
    python3 scripts/test_storybook_ui_harness_public_options.py
    python3 scripts/test_storybook_ui_harness_public_options_feedback.py
    python3 scripts/test_storybook_ui_harness_public_options_specialized.py

_test-ci-policy:
    python3 scripts/test_coverage_xvfb.py
    python3 scripts/test_core_public_api_neutral.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/test_native_ime_contract_ci.py
    python3 scripts/test_assert_v070_recovery.py
    python3 scripts/test_release_validation_scope.py
    python3 scripts/test_metadata_evidence.py
    python3 scripts/test_scoped_ci_contract.py

# Backward-compatible alias for older local workflows
kuw-guardrails: kuc-guardrails

# Verify the registry-safe raster host compiles without GUI runtime dependencies.
raster-host-contract:
    {{CARGO_GUARD}} run -- bash -c 'set -e; {{CARGO_TOOL}} check -p katana-ui-core --no-default-features --features raster-host --locked; CARGO="{{CARGO_TOOL}}" bash scripts/assert-core-dependency-boundary.sh; bash scripts/assert-core-public-api-neutral.sh'

# Install repository-local git hooks
install-hooks:
    bash scripts/install-git-hooks.sh

# Run hook policy validation fixtures.
hook:
    python3 scripts/test_hook_policy.py
