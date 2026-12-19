set shell := ["bash", "-uc"]
import 'just/development.just'
import 'just/automation.just'
import 'just/maintenance.just'

KUC_WORKSPACE_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"
KUC_FORMAT_PACKAGES := "-p katana-ui-core -p katana-ui-core-storybook -p kuc-consumer-app"
default: help
fmt:
    {{CARGO_GUARD}} run -- {{CARGO_TOOL}} fmt {{KUC_FORMAT_PACKAGES}}
    {{CARGO_GUARD}} run -- {{CARGO_TOOL}} fmt -p katana-ui-core-native-ime-evidence
fmt-check:
    {{CARGO}} fmt {{KUC_FORMAT_PACKAGES}} -- --check
    {{CARGO}} fmt -p katana-ui-core-native-ime-evidence -- --check
lint:
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --lib --all-features --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --lib --no-default-features --features egui,native-ime-evidence --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --tests --no-default-features --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core --all-targets --all-features --locked -- -D warnings
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core-storybook -p kuc-consumer-app --all-targets --all-features --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports
    {{CARGO}} clippy -j {{JOBS}} -p katana-ui-core -p katana-ui-core-native-ime-evidence --all-targets --all-features --locked -- -D warnings

consumer-app-contract:
    {{CARGO}} test -p kuc-consumer-app --locked
    {{CARGO}} test -p katana-ui-core --test generic_rust_app_contract --locked
    {{CARGO}} test -p katana-ui-core --test generic_rust_app_layout_contract --locked
    {{CARGO}} test -p katana-ui-core --test generic_rust_app_action_contract --locked
kuc-guardrails:
    #!/usr/bin/env bash
    set -euo pipefail
    length_scope=--all
    if [[ -n "${KUC_GUARDRAILS_SCOPE:-}" ]]; then length_scope=--index; fi
    python3 scripts/hooks/file_length.py "$length_scope"
    requested_scope="${KUC_GUARDRAILS_SCOPE:-full}"
    case "$requested_scope" in
      full) just kuc-guardrails-full ;;
      automation) just kuc-guardrails-automation ;;
      documentation) just kuc-guardrails-documentation ;;
      receipt) just kuc-guardrails-receipt ;;
      *) echo "KUC guardrails: invalid requested scope '$requested_scope'." >&2; exit 1 ;;
    esac
kuc-guardrails-full: consumer-app-contract
    python3 scripts/hooks/test_docs_scope.py
    python3 scripts/test_cargo_guard.py
    python3 scripts/test_resource_admission.py
    python3 scripts/hooks/test_full_guard_receipt.py
    just _test-ci-policy
    python3 scripts/test_next_storybook_page_change.py
    python3 scripts/coverage/run-test-binaries.py --self-test
    python3 scripts/test_coverage_ci_storage.py
    python3 scripts/test_strict_coverage_measure.py
    python3 scripts/test_storybook_reflection_audit.py
    just _test-ui-harness
    python3 scripts/test_storybook_manual_acceptance_queue.py
    python3 scripts/test_storybook_manual_acceptance_review.py
    python3 scripts/test_storybook_manual_acceptance_status.py
    python3 scripts/test_storybook_manual_acceptance_next.py
    python3 scripts/test_storybook_manual_acceptance_approval_template.py
    python3 scripts/test_storybook_manual_acceptance_complete_next.py
    python3 scripts/test_storybook_manual_acceptance_mark_approved.py
    python3 scripts/test_storybook_manual_acceptance_approve.py
    python3 scripts/test_storybook_manual_acceptance_smoke.py
    python3 scripts/test_storybook_manual_acceptance_final_gate.py
    python3 scripts/test_storybook_interaction_pending_only.py
    just _test-verification-state
    python3 scripts/test_release_check_targets.py
    python3 scripts/test_publication_admission.py
    python3 scripts/test_scope_receipt.py
    python3 scripts/test_verify_reusable_release_evidence.py
    python3 scripts/test_split_gate_evidence.py
    python3 scripts/test_release_cleanup.py
    python3 scripts/storybook_native_window_probe.py --self-test
    python3 scripts/assert-strict-coverage-json.py --self-test
    python3 scripts/assert-strict-coverage-lcov.py --self-test
    python3 scripts/test_assert_strict_coverage_lcov.py
    python3 scripts/coverage/image-runtime-id.py --self-test
    python3 scripts/assert-kuc-release-readiness.py --self-test
    python3 scripts/assert-kuc-release-readiness.py
    python3 scripts/assert-storybook-consumer-contract.py --self-test
    python3 scripts/assert-storybook-consumer-contract.py
    python3 scripts/assert-kuc-guardrails.py
    just raster-host-contract
    python3 scripts/assert-root-plan-task-drift.py
storybook-reflection-audit:
    python3 scripts/assert-storybook-reflection-audit.py --strict

unit-test:
    {{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --all-features --locked --no-fail-fast
integration-test: consumer-app-contract
e2e-test:
    {{CARGO_GUARD}} run -- bash scripts/storybook-requirement-gate.sh
smoke-test: storybook-smoke storybook-interaction-smoke

coverage: fmt-check ast-lint
    just coverage-container
coverage-iterate: fmt-check ast-lint
    just coverage-container-iterate
coverage-adapter-supplement test_target test_filter: fmt-check ast-lint
    KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} just coverage-container-adapter-supplement
coverage-linux:
    {{CARGO_GUARD}} try-run -- env CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh
coverage-linux-iterate:
    {{CARGO_GUARD}} try-run -- env KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh
coverage-linux-adapter-supplement test_target test_filter:
    {{CARGO_GUARD}} try-run -- env KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh
coverage-container:
    {{CARGO_GUARD}} clean -- python3 scripts/coverage/volumes.py remove-unused
    KUC_COVERAGE_EPHEMERAL_CLEANUP=1 bash scripts/coverage/prepare-ci-storage.sh "{{REPO_ROOT}}"
    just _coverage-container-run 0
coverage-container-iterate:
    just _coverage-container-run 1
coverage-container-adapter-supplement:
    just _coverage-container-run 1
_coverage-container-run reuse:
    {{CARGO_GUARD}} try-run -- bash scripts/coverage/build-and-run.sh "{{COVERAGE_IMAGE}}" "{{REPO_ROOT}}" "{{COVERAGE_BUILD_JOBS}}" "{{COVERAGE_TEST_THREADS}}" "{{reuse}}"
egui-adapter-lint:
    {{CARGO}} clippy -p katana-ui-core --all-targets --all-features --locked -- -D warnings
egui-adapter-contract: fmt-check ast-lint egui-adapter-lint
    {{CARGO}} test -p katana-ui-core --lib --test 'egui_*' --all-features --locked --no-fail-fast

release-ready pr metadata_scope="false":
    #!/usr/bin/env bash
    set -euo pipefail
    expected_head="$({{PROXY}}git rev-parse HEAD)"
    metadata_args=()
    if [[ "{{metadata_scope}}" == true || "{{metadata_scope}}" == metadata_scope=true ]]; then metadata_args+=(--metadata-scope); fi
    {{PROXY}}python3 scripts/release/verification_state.py verify --ready --repository {{quote(RELEASE_REPO)}} --pr-number {{quote(pr)}} --expected-pr-head "${expected_head}" "${metadata_args[@]}"
    {{PROXY}}gh pr ready {{quote(pr)}} --repo {{quote(RELEASE_REPO)}}
release-merge pr metadata_scope="false":
    #!/usr/bin/env bash
    set -euo pipefail
    expected_head="$({{PROXY}}git rev-parse HEAD)"
    metadata_args=()
    if [[ "{{metadata_scope}}" == true || "{{metadata_scope}}" == metadata_scope=true ]]; then metadata_args+=(--metadata-scope); fi
    {{PROXY}}python3 scripts/release/verification_state.py verify --merge --repository {{quote(RELEASE_REPO)}} --pr-number {{quote(pr)}} --expected-pr-head "${expected_head}" "${metadata_args[@]}"
    {{PROXY}}gh pr merge {{quote(pr)}} --repo {{quote(RELEASE_REPO)}} --merge --match-head-commit "${expected_head}"
check: fmt-check ast-lint check-types lint unit-test native-ime-contract kuc-guardrails overlay-lifecycle-lint menu-button-contract
    @echo "checks passed"

storybook:
    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings
    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 0
storybook-summary:
    {{CARGO}} rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings
    {{CARGO}} run -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked
storybook-modal:
    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings
    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-modal-window 0
storybook-check:
    {{CARGO}} rustc -p katana-ui-core-storybook --lib --locked -- -D warnings
    {{CARGO}} rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings
storybook-visual-snapshot:
    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings
    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --visual-snapshot target/storybook-panel.png

release-readiness-check: integration-test e2e-test smoke-test
    python3 scripts/assert-kuc-release-readiness.py --self-test
    python3 scripts/assert-kuc-release-readiness.py
release-verify: check coverage _release-verify-common
_release-verify-common:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    {{CARGO}} package -p katana-ui-core --locked --allow-dirty
    {{CARGO}} publish -p katana-ui-core --dry-run --locked --allow-dirty
    bash scripts/release/verify-core-release-scope.sh "{{VERSION}}"
release-verify-noncoverage: check _release-verify-common
release-check: release-target-check fmt-check ast-lint release-readiness-check release-verify
    bash scripts/release/assert-crate-not-published.sh "{{VERSION}}"
release-check-noncoverage: release-target-check fmt-check ast-lint release-readiness-check release-verify-noncoverage
    bash scripts/release/assert-crate-not-published.sh "{{VERSION}}"
release-local-cleanup:
    python3 scripts/release/cleanup-release-branches.py --version "{{VERSION}}" --repo "{{RELEASE_REPO}}"
storybook-interaction-smoke:
    {{CARGO_GUARD}} run -- bash scripts/storybook-interaction-smoke.sh

storybook-manual-acceptance-smoke:
    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --headless-interaction-audit
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_smoke.py
storybook-manual-acceptance-status:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_status.py
storybook-manual-acceptance-next:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_next.py
storybook-manual-acceptance-approval-template:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_approval_template.py
storybook-manual-acceptance-complete-next approved_by approved_at:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_complete_next.py --approved-by "{{approved_by}}" --approved-at "{{approved_at}}"
storybook-manual-acceptance-mark-approved page approved_by approved_at:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_mark_approved.py --page "{{page}}" --approved-by "{{approved_by}}" --approved-at "{{approved_at}}"
storybook-manual-acceptance-approve page:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_approve.py --page "{{page}}"
storybook-manual-acceptance-final-gate:
    PYTHONPATH=scripts python3 scripts/storybook_manual_acceptance_final_gate.py
storybook-kuc-dod-final: storybook-manual-acceptance-final-gate storybook-interaction-smoke
storybook-interaction-pending-only:
    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --headless-interaction-audit
    PYTHONPATH=scripts python3 scripts/storybook_interaction_pending_only.py

cargo-test:
    {{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --locked
storybook-regression: cargo-test storybook-check ast-lint kuc-guardrails overlay-lifecycle-lint menu-button-contract storybook-smoke storybook-manual-acceptance-smoke storybook-interaction-pending-only storybook-interaction-smoke storybook-requirement-gate
