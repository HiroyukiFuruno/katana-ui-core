#!/usr/bin/env bash
set -euo pipefail

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "strict coverage requires Linux with Xvfb" >&2
  exit 1
fi

coverage_storage_dir="${CARGO_TARGET_DIR:-target}"
mkdir -p "${coverage_storage_dir}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
coverage_min_free_gib="${KUC_COVERAGE_MIN_FREE_GIB:-80}"
if [[ ! "${coverage_min_free_gib}" =~ ^[1-9][0-9]*$ ]]; then
  echo "KUC_COVERAGE_MIN_FREE_GIB must be a positive integer" >&2
  exit 1
fi
# WHY: 80 GiB は build/test の入場ゲートとして維持し、profraw 生成後の
# report は枯渇前停止に必要な最小予約だけを独立して確認する。
coverage_report_min_free_gib="${KUC_COVERAGE_REPORT_MIN_FREE_GIB:-4}"
if [[ ! "${coverage_report_min_free_gib}" =~ ^[1-9][0-9]*$ ]] \
  || ((coverage_report_min_free_gib < 4)); then
  echo "KUC_COVERAGE_REPORT_MIN_FREE_GIB must be an integer of at least 4 GiB" >&2
  exit 1
fi
python3 scripts/maintenance/resource_admission.py --path "${coverage_storage_dir}" \
  --jobs "${CARGO_BUILD_JOBS}" --minimum-free-gib "${coverage_min_free_gib}"

if ! command -v Xvfb >/dev/null; then
  echo "Xvfb is required for strict native-window coverage" >&2
  exit 1
fi

KUC_XVFB_REAL_TEST=1 python3 scripts/test_coverage_xvfb.py

if [[ -n "${CARGO:-}" ]]; then
  read -r -a cargo_command <<<"${CARGO}"
elif command -v rtk >/dev/null; then
  cargo_command=(rtk cargo)
else
  cargo_command=(cargo)
fi

run_cargo() {
  "${cargo_command[@]}" "$@"
}

run_cargo_raw() {
  if [[ "${cargo_command[0]}" == "rtk" ]]; then
    rtk proxy "${cargo_command[@]:1}" "$@"
  else
    "${cargo_command[@]}" "$@"
  fi
}

display_number=99
while [[ -e "/tmp/.X${display_number}-lock" || -S "/tmp/.X11-unix/X${display_number}" ]]; do
  display_number=$((display_number + 1))
done
xvfb_log="${CARGO_TARGET_DIR:-target}/kuc-xvfb.log"
mkdir -p "$(dirname "${xvfb_log}")"
Xvfb ":${display_number}" -screen 0 1600x1200x24 -nolisten tcp -ac -noreset >"${xvfb_log}" 2>&1 &
xvfb_pid=$!

cleanup_xvfb() {
  kill "${xvfb_pid}" 2>/dev/null || true
  wait "${xvfb_pid}" 2>/dev/null || true
}

finalize_coverage_process() {
  local exit_status=$?
  trap - EXIT
  if [[ "${coverage_transaction_active:-0}" == "1" ]]; then
    write_coverage_profile_state invalid
    write_coverage_strict_state invalid
  fi
  cleanup_xvfb
  exit "${exit_status}"
}
trap finalize_coverage_process EXIT

for _ in {1..100}; do
  if [[ -S "/tmp/.X11-unix/X${display_number}" ]]; then
    break
  fi
  if ! kill -0 "${xvfb_pid}" 2>/dev/null; then
    cat "${xvfb_log}" >&2
    exit 1
  fi
  sleep 0.1
done
if [[ ! -S "/tmp/.X11-unix/X${display_number}" ]]; then
  echo "Xvfb did not create its X11 socket" >&2
  cat "${xvfb_log}" >&2
  exit 1
fi
export DISPLAY=":${display_number}"
export XDG_RUNTIME_DIR="${CARGO_TARGET_DIR:-target}/kuc-xdg-runtime"
mkdir -p "${XDG_RUNTIME_DIR}"
chmod 700 "${XDG_RUNTIME_DIR}"
export KUC_STORYBOOK_MOUSE_TRACE="${CARGO_TARGET_DIR:-target}/kuc-storybook-mouse-trace.jsonl"
# LLVM更新で実行済みgeneric関数が未到達の最適化instanceとして集計されないようにする。
# workspaceは0、外部依存はCargo.tomlのpackage overrideで2を維持する。
export CARGO_PROFILE_TEST_OPT_LEVEL=0

coverage_target_dir="${coverage_storage_dir}/llvm-cov-target"
coverage_reuse="${KUC_COVERAGE_REUSE:-0}"
coverage_test_threads="${COVERAGE_TEST_THREADS:-8}"
coverage_supplement_target="${KUC_COVERAGE_SUPPLEMENT_TARGET:-lib}"
coverage_supplement_filter="${KUC_COVERAGE_SUPPLEMENT_FILTER:-}"
coverage_runtime="${KUC_COVERAGE_RUNTIME:-native}"
coverage_image_id="${KUC_COVERAGE_IMAGE_ID:-}"
coverage_profile_path="${coverage_storage_dir}/kuc-workspace-coverage-profile-v3.sha256"
coverage_strict_state_path="${coverage_profile_path}.strict-state"
coverage_report_path="${coverage_storage_dir}/kuc-workspace-coverage-summary.json"
coverage_lcov_path="${coverage_storage_dir}/kuc-workspace-coverage.lcov"
coverage_diagnostics_dir="${KUC_COVERAGE_LOG_DIR:-${coverage_target_dir}/kuc-coverage-diagnostics}"
coverage_started_at="${SECONDS}"
coverage_transaction_active=0
coverage_target_ownership_verified=0
source scripts/coverage/target.sh
source scripts/coverage/profile.sh
source scripts/coverage/report.sh
source scripts/coverage/execution.sh
if [[ -n "${coverage_supplement_filter}" ]]; then
  run_cargo_raw test \
    -p katana-ui-core \
    "${coverage_supplement_target_args[@]}" \
    --all-features \
    --locked \
    "${coverage_supplement_filter}" -- \
    --include-ignored \
    --test-threads="${coverage_test_threads}"
  run_coverage_report "summary-json" \
    "${coverage_packages[@]}" \
    --json \
    --summary-only \
    --output-path "${coverage_report_path}" \
    --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\.rs$|[^/]+_tests\.rs$)'
else
  coverage_run_dir="${coverage_target_dir}/kuc-test-run-${BASHPID}"
  coverage_metadata_path="${coverage_run_dir}/metadata.json"
  coverage_artifacts_path="${coverage_run_dir}/artifacts.jsonl"
  mkdir -p "${coverage_run_dir}"
  run_cargo_raw metadata --format-version 1 --no-deps --locked \
    >"${coverage_metadata_path}"
  coverage_build_started_at="${SECONDS}"
  run_cargo_raw test \
    "${coverage_packages[@]}" \
    --all-targets \
    --all-features \
    --locked \
    --no-run \
    --message-format=json \
    >"${coverage_artifacts_path}"
  echo "coverage phase=instrumented-build elapsed_seconds=$((SECONDS - coverage_build_started_at))"
  python3 scripts/coverage/run-test-binaries.py \
    --artifact-json "${coverage_artifacts_path}" \
    --metadata-json "${coverage_metadata_path}" \
    --logs-dir "${coverage_run_dir}/logs" \
    --max-parallel-binaries "${coverage_parallel_binaries}" \
    --test-threads "${coverage_threads_per_binary}"
  run_coverage_report "summary-json" \
    "${coverage_packages[@]}" \
    --json \
    --summary-only \
    --output-path "${coverage_report_path}" \
    --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\.rs$|[^/]+_tests\.rs$)'
fi
check_coverage_capacity summary-report "${coverage_report_min_free_gib}"
python3 scripts/assert-strict-coverage-json.py --validate-profile "${coverage_report_path}"
check_coverage_capacity lcov-report "${coverage_report_min_free_gib}"
run_coverage_report "lcov" \
  "${coverage_packages[@]}" \
  --lcov \
  --output-path "${coverage_lcov_path}" \
  --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\.rs$|[^/]+_tests\.rs$)'
write_coverage_profile_state "${pending_profile_signature}"
coverage_transaction_active=0
if python3 scripts/assert-strict-coverage-lcov.py "${coverage_lcov_path}"; then
  write_coverage_strict_state "passed:${pending_profile_signature}"
else
  write_coverage_strict_state "failed:${pending_profile_signature}"
  run_coverage_report "detail-json" \
    "${coverage_packages[@]}" \
    --json \
    --output-path "${coverage_diagnostics_dir}/kuc-workspace-coverage-detail.json" \
    --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\.rs$|[^/]+_tests\.rs$)'
  # 失敗したCIでも不足行を特定できるよう、同じprofile・scopeの診断をログへ残す。
  run_cargo_raw llvm-cov report --show-missing-lines --quiet \
    "${coverage_packages[@]}" \
    --ignore-filename-regex '(^|/)(tests/|[^/]+_tests/|tests\.rs$|[^/]+_tests\.rs$)' \
    | tee "${coverage_diagnostics_dir}/kuc-workspace-coverage-missing-lines.txt"
  echo "coverage test and report elapsed seconds: $((SECONDS - coverage_test_started_at))"
  echo "strict coverage elapsed seconds: $((SECONDS - coverage_started_at))"
  exit 1
fi
echo "coverage test and report elapsed seconds: $((SECONDS - coverage_test_started_at))"
echo "strict coverage elapsed seconds: $((SECONDS - coverage_started_at))"
