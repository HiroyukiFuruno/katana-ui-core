REPO_ROOT := justfile_directory()
RTK := env_var_or_default("RTK", `command -v rtk 2> /dev/null || true`)
RTK_CMD := if RTK == "" { "" } else { RTK + " " }
PROXY := if RTK == "" { "" } else { RTK + " proxy " }
JOBS := env_var_or_default("JOBS", "2")
CARGO_TOOL := env_var_or_default("CARGO", RTK_CMD + "cargo")
CARGO_GUARD := (if RTK == "" { "python3 " } else { RTK + " proxy python3 " }) + quote(REPO_ROOT / "scripts/maintenance/cargo_guard.py")
CARGO := CARGO_GUARD + " shared -- " + CARGO_TOOL
COVERAGE_BUILD_JOBS := env_var_or_default("CARGO_BUILD_JOBS", JOBS)
COVERAGE_TEST_THREADS := env_var_or_default("COVERAGE_TEST_THREADS", "8")
VERSION := env_var_or_default("VERSION", `awk -F '"' '/^version = / { print $2; exit }' Cargo.toml`)
VERSION_BARE := replace(VERSION, "v", "")
COVERAGE_MIN_LINES := "100"
COVERAGE_IMAGE := "katana-ui-core-coverage:rust-1.97.1"
RELEASE_REPO := env_var_or_default("RELEASE_REPO", "HiroyukiFuruno/katana-ui-core")
KAL_VERSION := env_var_or_default("KAL_VERSION", "0.6.0")

# Show this help
help:
    @just --list --unsorted

# Check workspace type safety
check-types:
    {{CARGO_GUARD}} try-run -- bash scripts/maintenance/run-resource-command.sh "{{REPO_ROOT}}" "{{JOBS}}" {{CARGO_TOOL}} check --workspace --locked

# Verify native evidence contracts; synthetic input here does not attest OS origin.
native-ime-contract:
    python3 scripts/test_package_native_ime_tools.py
    {{CARGO}} test -p katana-ui-core-native-ime-evidence --locked
    {{CARGO}} test -p katana-ui-core --no-default-features --features native-ime-evidence --test native_ime_evidence_contract --test native_ime_verify_cli_contract --locked
    {{CARGO}} test -p katana-ui-core --features egui,native-ime-evidence --test native_unicode_session_contract --locked
    {{CARGO}} check -p katana-ui-core-native-ime-evidence --locked
    {{CARGO}} clippy -p katana-ui-core -p katana-ui-core-native-ime-evidence --all-targets --all-features --locked -- -D warnings

# Run Storybook page structure checks
storybook-ast-lint:
    python3 scripts/assert-storybook-page-layout.py

# Reject direct overlay lifecycle calls outside the shared guard.
overlay-lifecycle-lint:
    bash scripts/assert-overlay-lifecycle.sh

# Check MenuButton placement and close behavior contracts.
menu-button-contract:
    bash scripts/assert-menu-button-contract.sh

# 既存のテスト実行入口との互換性を保つ。
test: unit-test

# Check Storybook pages can build without opening visible windows.
storybook-smoke:
    {{CARGO_GUARD}} run -- bash scripts/storybook-headless-smoke.sh

# Drive the visible Storybook native window with OS input and write per-page traces.
storybook-native-window-probe:
    python3 scripts/storybook_native_window_probe.py

# Drive native window acceptance scenarios for pages still blocked from release readiness.
storybook-native-window-matrix:
    {{CARGO_GUARD}} try-run -- bash scripts/maintenance/run-native-matrix.sh "{{REPO_ROOT}}" "{{JOBS}}"

# Print manual acceptance checklist for pages still waiting on user confirmation.
storybook-manual-acceptance-review:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_review.py

# Open only the next manual acceptance page in dependency order.
storybook-manual-acceptance-next-open:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_next.py --open

# Check Storybook pages against requirement scenarios, not only crash-free launch.
storybook-requirement-gate:
    {{CARGO_GUARD}} run -- bash scripts/storybook-requirement-gate.sh
