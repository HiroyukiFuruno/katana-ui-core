if [[ -n "${coverage_supplement_filter}" && "${coverage_reuse}" != "1" ]]; then
  echo "KUC_COVERAGE_SUPPLEMENT_FILTER requires reuse enabled" >&2
  exit 1
fi
if [[ -z "${coverage_supplement_filter}" && "${coverage_supplement_target}" != "lib" ]]; then
  echo "KUC_COVERAGE_SUPPLEMENT_TARGET requires KUC_COVERAGE_SUPPLEMENT_FILTER" >&2
  exit 1
fi
case "${coverage_supplement_target}" in
  lib)
    coverage_supplement_target_args=(--lib)
    ;;
  *[!a-zA-Z0-9_-]* | "")
    echo "KUC_COVERAGE_SUPPLEMENT_TARGET must be lib or an integration test target" >&2
    exit 1
    ;;
  *)
    coverage_supplement_target_args=(--test "${coverage_supplement_target}")
    ;;
esac
case "${coverage_reuse}" in
  0)
    coverage_mode="clean"
    coverage_cleanup_mode="clean"
    pending_profile_signature="$(coverage_profile_signature)"
    ;;
  1)
    if [[ -n "${coverage_supplement_filter}" ]]; then
      coverage_mode="supplement"
      if [[ ! -f "${coverage_profile_path}" ]]; then
        echo "coverage supplement requires a complete full-workspace profile" >&2
        exit 1
      fi
      current_profile_signature="$(coverage_profile_signature)"
      if [[ "$(<"${coverage_profile_path}")" != "${current_profile_signature}" ]]; then
        echo "coverage profile is incomplete or its production inputs changed; rerun full coverage before supplementing" >&2
        exit 1
      fi
      coverage_cleanup_mode="none"
      pending_profile_signature="${current_profile_signature}"
    else
      pending_profile_signature="$(coverage_profile_signature)"
      if [[ -f "${coverage_profile_path}" \
        && "$(<"${coverage_profile_path}")" == "${pending_profile_signature}" ]]; then
        coverage_mode="reuse"
        coverage_cleanup_mode="profraw"
      else
        coverage_mode="rebuild"
        coverage_cleanup_mode="workspace"
      fi
    fi
    ;;
  *)
    echo "KUC_COVERAGE_REUSE must be 0 or 1" >&2
    exit 1
    ;;
esac
if [[ "${coverage_test_threads}" == "auto" ]]; then
  coverage_test_threads="$(getconf _NPROCESSORS_ONLN 2>/dev/null || true)"
  if [[ ! "${coverage_test_threads}" =~ ^[1-9][0-9]*$ ]]; then
    coverage_test_threads=4
  elif ((coverage_test_threads > 12)); then
    coverage_test_threads=12
  fi
elif [[ ! "${coverage_test_threads}" =~ ^[1-9][0-9]*$ ]]; then
  echo "COVERAGE_TEST_THREADS must be auto or a positive integer" >&2
  exit 1
fi
coverage_parallel_binaries=2
if ((coverage_test_threads < coverage_parallel_binaries)); then
  coverage_parallel_binaries=1
fi
coverage_threads_per_binary="$((coverage_test_threads / coverage_parallel_binaries))"
check_coverage_capacity() {
  local phase="$1"
  local minimum_free_gib="${2:-${coverage_min_free_gib}}"
  local available_kib
  local required_kib="$((minimum_free_gib * 1024 * 1024))"
  available_kib="$(df -Pk "${coverage_storage_dir}" | awk 'NR == 2 { print $4 }')"
  if [[ ! "${available_kib}" =~ ^[0-9]+$ ]] || ((available_kib < required_kib)); then
    echo "strict coverage requires at least ${minimum_free_gib} GiB free before phase ${phase}" >&2
    return 75
  fi
}
ensure_coverage_target_cache_dir
invalidate_coverage_profile
export CARGO_TARGET_DIR="${coverage_target_dir}"
eval "$(run_cargo_raw llvm-cov show-env --sh)"
case "${coverage_cleanup_mode}" in
  clean)
    run_cargo clean --target-dir "${coverage_target_dir}"
    run_cargo llvm-cov clean --workspace
    ;;
  profraw)
    run_cargo llvm-cov clean --profraw-only
    ;;
  workspace)
    run_cargo llvm-cov clean --workspace
    ;;
  none)
    ;;
esac
restore_coverage_target_owner_marker_after_cleanup
check_coverage_capacity instrumented-build
mkdir -p "${coverage_diagnostics_dir}"
echo "coverage mode: ${coverage_mode}; scope: full; parallel binaries: ${coverage_parallel_binaries}; test threads per binary: ${coverage_threads_per_binary}"
coverage_test_started_at="${SECONDS}"
