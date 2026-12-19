from pathlib import Path
from coverage_source import strict_source
from .container_scripts import check_container_scripts
from .coverage_requirements import check_coverage_requirements
from .missing_tokens import path_label
from .report_transaction import check_report_transaction
from .root import ROOT


def justfile_test_scope_failures(root: Path = ROOT) -> list[str]:
    justfile = root / "Justfile"
    if not justfile.exists():
        return [f"{path_label(justfile, root)}: Justfile is missing"]
    source = justfile.read_text(encoding="utf-8")
    justfile_required = (
        "egui-adapter-contract: fmt-check ast-lint egui-adapter-lint",
        "egui-adapter-lint:\n    {{CARGO}} clippy -p katana-ui-core --all-targets --all-features --locked -- -D warnings",
        "{{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --all-features --locked",
        "bash scripts/run-strict-coverage.sh",
        "{{CARGO}} test {{KUC_WORKSPACE_PACKAGES}} --all-targets --locked",
        'coverage: fmt-check ast-lint\n    just coverage-container',
        "coverage-iterate: fmt-check ast-lint\n    just coverage-container-iterate",
        "coverage-adapter-supplement test_target test_filter: fmt-check ast-lint\n    KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} just coverage-container-adapter-supplement",
        '{{CARGO_GUARD}} try-run -- env CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh',
        '{{CARGO_GUARD}} try-run -- env KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh',
        '{{CARGO_GUARD}} try-run -- env KUC_COVERAGE_SUPPLEMENT_TARGET={{quote(test_target)}} KUC_COVERAGE_SUPPLEMENT_FILTER={{quote(test_filter)}} KUC_COVERAGE_REUSE=1 CARGO="{{CARGO_TOOL}}" bash scripts/run-strict-coverage.sh',
        "_coverage-container-run reuse:",
        'bash scripts/coverage/build-and-run.sh "{{COVERAGE_IMAGE}}" "{{REPO_ROOT}}" "{{COVERAGE_BUILD_JOBS}}" "{{COVERAGE_TEST_THREADS}}" "{{reuse}}"',
        "check: fmt-check ast-lint check-types lint unit-test",
        "python3 scripts/assert-strict-coverage-json.py --self-test",
        "python3 scripts/assert-strict-coverage-lcov.py --self-test",
        "python3 scripts/coverage/image-runtime-id.py --self-test",
        "python3 scripts/coverage/run-test-binaries.py --self-test",
        "python3 scripts/test_coverage_ci_storage.py",
        "release-check: release-target-check fmt-check ast-lint release-readiness-check release-verify",
        'release-local-cleanup:\n    python3 scripts/release/cleanup-release-branches.py --version "{{VERSION}}" --repo "{{RELEASE_REPO}}"',
    )
    justfile_forbidden = (
        "{{CARGO}} test --workspace",
        "{{CARGO}} llvm-cov --workspace",
        'RUSTFLAGS="-D warnings" cargo test --workspace',
        "cargo test --workspace",
        "KUC_COVERAGE_SCOPE",
    )
    failures = [
        f"{path_label(justfile, root)}: Rust test gate must scope execution to KUC workspace packages with `{token}`"
        for token in justfile_required
        if token not in source
    ]
    failures.extend(
        f"{path_label(justfile, root)}: Rust test gate must not execute path dependency tests with `{token}`"
        for token in justfile_forbidden
        if token in source
    )
    coverage_script = root / "scripts" / "run-strict-coverage.sh"
    if not coverage_script.exists():
        failures.append(
            f"{path_label(coverage_script, root)}: strict coverage script is missing"
        )
        return failures
    coverage_source = strict_source(coverage_script)
    check_coverage_requirements(root, coverage_script, coverage_source, failures)
    check_container_scripts(root, failures)
    check_report_transaction(root, coverage_script, coverage_source, failures)
    return failures


def coverage_workflow_routing_failures(root: Path = ROOT) -> list[str]:
    ci_workflow = root / ".github/workflows/test-and-build.yml"
    release_workflow = root / ".github/workflows/release-preflight.yml"
    failures: list[str] = []
    if not ci_workflow.exists():
        failures.append(f"{path_label(ci_workflow, root)}: CI workflow is missing")
    else:
        ci_source = ci_workflow.read_text(encoding="utf-8")
        ci_coverage_block = (
            "      - name: Run coverage\n"
            "        # WHY: release PR は release-preflight の release-check が同じ strict coverage を実行する。\n"
            "        if: >-\n"
            "          steps.reuse.outputs.reuse != 'true' && matrix.os == 'ubuntu-24.04' &&\n"
            "          !startsWith(github.head_ref, 'release/v')\n"
            "        env:\n"
            '          KUC_COVERAGE_EPHEMERAL_CLEANUP: "1"\n'
            "        run: just coverage\n"
        )
        if ci_coverage_block not in ci_source:
            failures.append(
                f"{path_label(ci_workflow, root)}: release PR must not duplicate strict coverage"
            )
    if not release_workflow.exists():
        failures.append(
            f"{path_label(release_workflow, root)}: release preflight workflow is missing"
        )
    else:
        release_source = release_workflow.read_text(encoding="utf-8")
        release_quality_gate_block = (
            "      - name: Quality gate\n"
            "        # WHY: release PR は直後の release-check が同じ check を内包するため二重実行しない。\n"
            "        if: github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')\n"
            "        run: just check\n"
        )
        if release_quality_gate_block not in release_source:
            failures.append(
                f"{path_label(release_workflow, root)}: release PR must not duplicate the quality gate inside release-check"
            )
        release_required = (
            "startsWith(github.head_ref, 'release/v')",
            'run: just VERSION="${{ steps.version.outputs.version }}" release-check',
        )
        failures.extend(
            f"{path_label(release_workflow, root)}: release PR coverage route must include `{token}`"
            for token in release_required
            if token not in release_source
        )
    return failures


def justfile_storybook_command_scope_failures(root: Path = ROOT) -> list[str]:
    justfile = root / "Justfile"
    if not justfile.exists():
        return [f"{path_label(justfile, root)}: Justfile is missing"]
    source = justfile.read_text(encoding="utf-8")
    required = (
        "{{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings",
        "{{CARGO}} rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings",
        "{{CARGO}} rustc -p katana-ui-core-storybook --lib --locked -- -D warnings",
        "{{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 0",
        "{{CARGO}} run -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked",
        "{{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-modal-window 0",
        "{{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --visual-snapshot target/storybook-panel.png",
    )
    forbidden = (
        'RUSTFLAGS="-D warnings" {{CARGO}} run',
        'RUSTFLAGS="-D warnings" {{CARGO}} check',
        'RUSTFLAGS="-D warnings" cargo run',
        'RUSTFLAGS="-D warnings" cargo check',
    )
    failures = [
        f"{path_label(justfile, root)}: Storybook command must deny warnings on the Storybook target with `{token}`"
        for token in required
        if token not in source
    ]
    failures.extend(
        f"{path_label(justfile, root)}: Storybook command must not deny warnings for path dependencies with `{token}`"
        for token in forbidden
        if token in source
    )
    return failures
