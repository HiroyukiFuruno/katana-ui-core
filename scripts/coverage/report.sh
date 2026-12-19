write_coverage_state() {
  local path="$1"
  local value="$2"
  local temporary_path="${path}.tmp.${BASHPID}"
  printf '%s\n' "${value}" >"${temporary_path}"
  mv "${temporary_path}" "${path}"
}

write_coverage_profile_state() {
  local value="$1"
  write_coverage_state "${coverage_profile_path}" "${value}"
}

write_coverage_strict_state() {
  local value="$1"
  write_coverage_state "${coverage_strict_state_path}" "${value}"
}

record_coverage_report_failure() {
  local phase="$1"
  local exit_status="$2"
  local command_log="$3"
  local metadata_path="${coverage_diagnostics_dir}/coverage-report-${phase}-failure.txt"
  local temporary_path="${metadata_path}.tmp.${BASHPID}"
  local coverage_file

  if ! {
    printf 'phase=%s\n' "${phase}"
    printf 'exit_status=%s\n' "${exit_status}"
    printf 'command_log=%s\n' "${command_log}"
    printf 'coverage_storage_dir=%s\n' "${coverage_storage_dir}"
    printf 'coverage_target_dir=%s\n' "${coverage_target_dir}"
    for coverage_file in "${coverage_report_path}" "${coverage_lcov_path}" "${coverage_profile_path}" "${coverage_strict_state_path}"; do
      if [[ -f "${coverage_file}" ]]; then
        printf 'artifact=%s bytes=%s\n' "${coverage_file}" "$(wc -c <"${coverage_file}")"
      else
        printf 'artifact=%s missing\n' "${coverage_file}"
      fi
    done
    printf 'target_profraw_count=%s\n' "$(find "${coverage_target_dir}" -type f -name '*.profraw' -print 2>/dev/null | wc -l)"
    printf 'storage_df=\n'
    df -Pk "${coverage_storage_dir}"
  } >"${temporary_path}"; then
    echo "failed to record strict coverage ${phase} report diagnostics" >&2
    return
  fi
  mv "${temporary_path}" "${metadata_path}"
}

run_coverage_report() {
  local phase="$1"
  shift
  local command_log="${coverage_diagnostics_dir}/coverage-report-${phase}.log"
  local report_started_at="${SECONDS}"

  if run_cargo llvm-cov report --quiet "$@" >"${command_log}" 2>&1; then
    cat "${command_log}"
    echo "coverage phase=${phase} elapsed_seconds=$((SECONDS - report_started_at))"
    return
  else
    local exit_status=$?
    record_coverage_report_failure "${phase}" "${exit_status}" "${command_log}"
    cat "${command_log}" >&2
    return "${exit_status}"
  fi
}

invalidate_coverage_profile() {
  coverage_transaction_active=1
  write_coverage_profile_state in-progress
  write_coverage_strict_state in-progress
}

coverage_packages=(
  -p katana-ui-core
  -p katana-ui-core-storybook
  -p kuc-consumer-app
)
