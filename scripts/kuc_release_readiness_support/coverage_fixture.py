def write_coverage_fixture(scripts):
    coverage_source = (
        "finalize_coverage_process() {\n"
        "  if [[ \"${coverage_transaction_active:-0}\" == \"1\" ]]; then\n"
        "    write_coverage_profile_state invalid\n"
        "    write_coverage_strict_state invalid\n"
        "  fi\n"
        "}\n"
        "trap finalize_coverage_process EXIT\n"
        "export CARGO_PROFILE_TEST_OPT_LEVEL=0\n"
        'coverage_storage_dir="${CARGO_TARGET_DIR:-target}"\n'
        'coverage_target_dir="${coverage_storage_dir}/llvm-cov-target"\n'
        'readonly coverage_target_owner_signature="katana-ui-core strict coverage target v1"\n'
        'readonly coverage_target_owner_filename=".kuc-strict-coverage-target-v1"\n'
        'echo "strict coverage target is unowned and not empty"\n'
        'coverage_reuse="${KUC_COVERAGE_REUSE:-0}"\n'
        'coverage_test_threads="${COVERAGE_TEST_THREADS:-8}"\n'
        'coverage_supplement_target="${KUC_COVERAGE_SUPPLEMENT_TARGET:-lib}"\n'
        'coverage_supplement_filter="${KUC_COVERAGE_SUPPLEMENT_FILTER:-}"\n'
        'coverage_runtime="${KUC_COVERAGE_RUNTIME:-native}"\n'
        'coverage_image_id="${KUC_COVERAGE_IMAGE_ID:-}"\n'
        "coverage_transaction_active=0\n"
        "coverage_target_ownership_verified=1\n"
        'coverage_profile_path="${coverage_storage_dir}/kuc-workspace-coverage-profile-v3.sha256"\n'
        'coverage_strict_state_path="${coverage_profile_path}.strict-state"\n'
        'coverage_report_path="${coverage_storage_dir}/kuc-workspace-coverage-summary.json"\n'
        'coverage_lcov_path="${coverage_storage_dir}/kuc-workspace-coverage.lcov"\n'
        'coverage_diagnostics_dir="${KUC_COVERAGE_LOG_DIR:-${coverage_target_dir}/kuc-coverage-diagnostics}"\n'
        "coverage_production_digest() { :; }\n"
        "coverage_profile_signature() { :; }\n"
        "native_coverage_runtime_id() { :; }\n"
        "write_coverage_state() { :; }\n"
        "write_coverage_profile_state() { :; }\n"
        "write_coverage_strict_state() { :; }\n"
        "record_coverage_report_failure() {\n"
        '  printf "phase=%s\\n" "${phase}"\n'
        '  printf "exit_status=%s\\n" "${exit_status}"\n'
        '  printf "target_profraw_count=%s\\n" "0"\n'
        "}\n"
        "run_coverage_report() { run_cargo llvm-cov report --quiet; }\n"
        "ensure_coverage_target_cache_dir() { :; }\n"
        "restore_coverage_target_owner_marker_after_cleanup() { :; }\n"
        "invalidate_coverage_profile() {\n"
        "  coverage_transaction_active=1\n"
        "  write_coverage_profile_state in-progress\n"
        "  write_coverage_strict_state in-progress\n"
        "}\n"
        "runtime-image-id=\n"
        "production-digest=\n"
        "Justfile\n"
        "scripts/run-strict-coverage.sh\n"
        "scripts/assert-strict-coverage-json.py\n"
        "scripts/assert-strict-coverage-lcov.py\n"
        "scripts/coverage/run-test-binaries.py\n"
        "scripts/coverage/image-runtime-id.py\n"
        "scripts/coverage/run-container.sh\n"
        "scripts/coverage/run-in-container.sh\n"
        "scripts/coverage/Dockerfile\n"
        "crates/katana-ui-core/Cargo.toml\n"
        "crates/katana-ui-core-storybook/Cargo.toml\n"
        "examples/kuc-consumer-app/Cargo.toml\n"
        "rust-toolchain.toml\n"
        "config.toml\n"
        "rustc -vV\n"
        "run_cargo llvm-cov --version\n"
        'getconf _NPROCESSORS_ONLN\n'
        'coverage_packages=(\n'
        'coverage_mode="rebuild"\n'
        'coverage_mode="reuse"\n'
        "echo \"coverage supplement requires a complete full-workspace profile\"\n"
        "echo \"coverage profile is incomplete or its production inputs changed; rerun full coverage before supplementing\"\n"
        "echo \"container coverage requires a validated runtime image identity\"\n"
        "echo \"native coverage does not accept KUC_COVERAGE_IMAGE_ID\"\n"
        "ensure_coverage_target_cache_dir\n"
        "invalidate_coverage_profile\n"
        'run_cargo clean --target-dir "${coverage_target_dir}"\n'
        "run_cargo llvm-cov clean --profraw-only\n"
        "run_cargo llvm-cov clean --workspace\n"
        "restore_coverage_target_owner_marker_after_cleanup\n"
        'echo "coverage mode: ${coverage_mode}"\n'
        "run_cargo_raw() { :; }\n"
        "run_cargo_raw llvm-cov show-env --sh\n"
        "run_cargo_raw metadata --format-version 1 --no-deps --locked\n"
        "run_cargo_raw test --include-ignored\n"
        "--message-format=json\n"
        "python3 scripts/coverage/run-test-binaries.py \\\n"
        '  --max-parallel-binaries "${coverage_parallel_binaries}" \\\n'
        '  --test-threads "${coverage_threads_per_binary}"\n'
        'coverage_min_free_gib="${KUC_COVERAGE_MIN_FREE_GIB:-80}"\n'
        'df -Pk "${coverage_storage_dir}"\n'
        "run_coverage_report \"summary-json\" \\\n"
        '  "${coverage_packages[@]}" --json --summary-only \\\n'
        '  --output-path "${coverage_report_path}" \\\n'
        "  --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\\.rs$|[^/]+_tests\\.rs$)'\n"
        "  -p katana-ui-core \\\n"
        "  -p katana-ui-core-storybook \\\n"
        "  -p kuc-consumer-app \\\n"
        "  --all-targets --all-features --locked\n"
        'python3 scripts/assert-strict-coverage-json.py --validate-profile "${coverage_report_path}"\n'
        "run_coverage_report \"lcov\" \\\n"
        '  "${coverage_packages[@]}" --lcov \\\n'
        '  --output-path "${coverage_lcov_path}" \\\n'
        "  --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\\.rs$|[^/]+_tests\\.rs$)'\n"
        'write_coverage_profile_state "${pending_profile_signature}"\n'
        "coverage_transaction_active=0\n"
        'if python3 scripts/assert-strict-coverage-lcov.py "${coverage_lcov_path}"; then\n'
        '  write_coverage_strict_state "passed:${pending_profile_signature}"\n'
        "else\n"
        '  write_coverage_strict_state "failed:${pending_profile_signature}"\n'
        "  run_cargo_raw llvm-cov report --show-missing-lines\n"
        "fi\n"
    )
    (scripts / "run-strict-coverage.sh").write_text(
        coverage_source,
        encoding="utf-8",
    )
    (scripts / "assert-strict-coverage-json.py").write_text(
        "def coverage_profile_failures(payload: object):\n"
        '    for metric in ("functions", "lines"):\n'
        "        if covered > count:\n"
        "            pass\n"
        "    if covered != count:\n"
        '        print(f"uncovered={count - covered}")\n'
        'if sys.argv[1] == "--validate-profile":\n'
        "    coverage_profile_failures(bad)\n"
        "strict_coverage_failures(good)\n"
        "strict_coverage_failures(bad)\n"
        "strict_coverage_failures(malformed)\n",
        encoding="utf-8",
    )
    (scripts / "assert-strict-coverage-lcov.py").write_text(
        "def strict_coverage_failures(report: str):\n"
        '    print("coverage lines must be 100%")\n'
        '    print("coverage functions must be 100%")\n'
        '    print("coverage report has no source files")\n'
        "if strict_coverage_failures(good):\n"
        "    pass\n"
        "if not strict_coverage_failures(bad_line):\n"
        "    pass\n"
        "if not strict_coverage_failures(bad_function):\n"
        "    pass\n"
        "if not strict_coverage_failures(\"\"):\n"
        "    pass\n",
        encoding="utf-8",
    )
