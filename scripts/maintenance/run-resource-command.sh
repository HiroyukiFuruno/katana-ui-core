#!/usr/bin/env bash
set -euo pipefail

resource_path="$1"
build_jobs="$2"
shift 2
if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
  mkdir -p "${CARGO_TARGET_DIR}"
  resource_path="${CARGO_TARGET_DIR}"
fi
attempts="${KUC_RESOURCE_ADMISSION_ATTEMPTS:-1}"
retry_seconds="${KUC_RESOURCE_ADMISSION_RETRY_SECONDS:-10}"
[[ "$attempts" =~ ^[1-9][0-9]*$ && "$retry_seconds" =~ ^[0-9]+$ ]] || exit 2
for ((attempt = 1; attempt <= attempts; attempt++)); do
  if "${PYTHON:-python3}" scripts/maintenance/resource_admission.py --path "${resource_path}" --jobs "${build_jobs}" \
    --minimum-free-gib "${KUC_BUILD_MIN_FREE_GIB:-2}"; then
    break
  else
    status=$?
    if [[ "$status" != 75 || "$attempt" == "$attempts" ]]; then exit "$status"; fi
    echo "Resource admission will be checked again (${attempt}/${attempts})." >&2
    sleep "$retry_seconds"
  fi
done
export CARGO_BUILD_JOBS="${build_jobs}"
exec "$@"
