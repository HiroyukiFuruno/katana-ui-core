from guardrails.python_source import read_support
from .missing_tokens import path_label


def check_report_transaction(root, coverage_script, coverage_source, failures):
    transaction_begin = coverage_source.find("coverage_transaction_active=1")
    profile_invalidate = coverage_source.find("write_coverage_profile_state in-progress")
    strict_invalidate = coverage_source.find("write_coverage_strict_state in-progress")
    transaction_start = coverage_source.find("\ninvalidate_coverage_profile\n")
    cache_marker_prepare = coverage_source.rfind(
        "ensure_coverage_target_cache_dir", 0, transaction_start
    )
    mutation_positions = (
        coverage_source.find('run_cargo clean --target-dir "${coverage_target_dir}"'),
        coverage_source.find("run_cargo llvm-cov clean --profraw-only"),
        coverage_source.find("run_cargo llvm-cov clean --workspace"),
        coverage_source.find("run_cargo_raw llvm-cov show-env --sh"),
        coverage_source.find("run_cargo_raw test"),
        coverage_source.find("python3 scripts/coverage/run-test-binaries.py"),
        coverage_source.find('run_coverage_report "summary-json"'),
    )
    profile_validation = coverage_source.rfind(
        "python3 scripts/assert-strict-coverage-json.py --validate-profile"
    )
    profile_finalize = coverage_source.rfind(
        'write_coverage_profile_state "${pending_profile_signature}"'
    )
    lcov_report = coverage_source.rfind('--output-path "${coverage_lcov_path}"')
    transaction_commit = coverage_source.rfind("coverage_transaction_active=0")
    strict_report = coverage_source.rfind(
        'if python3 scripts/assert-strict-coverage-lcov.py "${coverage_lcov_path}"; then'
    )
    strict_pass = coverage_source.rfind(
        'write_coverage_strict_state "passed:${pending_profile_signature}"'
    )
    strict_fail = coverage_source.rfind(
        'write_coverage_strict_state "failed:${pending_profile_signature}"'
    )
    if not (
        0
        <= transaction_begin
        < profile_invalidate
        < strict_invalidate
        < cache_marker_prepare
        < transaction_start
        < min(mutation_positions)
        <= max(mutation_positions)
        < profile_validation
        < lcov_report
        < profile_finalize
        < transaction_commit
        < strict_report
        < strict_pass
        < strict_fail
    ):
        failures.append(
            f"{path_label(coverage_script, root)}: coverage profile readiness and strict pass state must be finalized in fail-closed order"
        )
    coverage_checker = root / "scripts" / "assert-strict-coverage-json.py"
    if not coverage_checker.exists():
        failures.append(
            f"{path_label(coverage_checker, root)}: strict coverage JSON checker is missing"
        )
    else:
        checker_source = coverage_checker.read_text(encoding="utf-8")
        checker_required = (
            "def coverage_profile_failures(payload: object)",
            'for metric in ("functions", "lines")',
            "covered > count",
            "if covered != count:",
            "uncovered={count - covered}",
            'sys.argv[1] == "--validate-profile"',
            "coverage_profile_failures(bad)",
            "strict_coverage_failures(good)",
            "strict_coverage_failures(bad)",
            "strict_coverage_failures(malformed)",
        )
        failures.extend(
            f"{path_label(coverage_checker, root)}: strict coverage checker must include `{token}`"
            for token in checker_required
            if token not in checker_source
        )
    lcov_checker = root / "scripts" / "assert-strict-coverage-lcov.py"
    if not lcov_checker.exists():
        failures.append(
            f"{path_label(lcov_checker, root)}: strict coverage LCOV checker is missing"
        )
    else:
        lcov_checker_source = read_support(lcov_checker, "strict_coverage_lcov_support")
        lcov_checker_required = (
            "def strict_coverage_failures(report: str)",
            "coverage lines must be 100%",
            "coverage functions must be 100%",
            "coverage report has no source files",
            "if strict_coverage_failures(good):",
            "if not strict_coverage_failures(bad_line):",
            "if not strict_coverage_failures(bad_function):",
            "if not strict_coverage_failures(\"\"):",
        )
        failures.extend(
            f"{path_label(lcov_checker, root)}: strict coverage LCOV checker must include `{token}`"
            for token in lcov_checker_required
            if token not in lcov_checker_source
        )
