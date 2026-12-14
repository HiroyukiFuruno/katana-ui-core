#!/usr/bin/env bash
set -euo pipefail

case "${KUC_COVERAGE_EPHEMERAL_CLEANUP:-1}" in
  0) exit 0 ;;
  1) ;;
  *) echo "KUC_COVERAGE_EPHEMERAL_CLEANUP must be 0 or 1" >&2; exit 1 ;;
esac
if [[ "$#" -ne 1 || -n "${CARGO_TARGET_DIR:-}" ]]; then
  echo "coverage storage cleanup requires the repository default target directory" >&2
  exit 1
fi
coverage_repo="$(git rev-parse --show-toplevel)"
if [[ "$1" != "${coverage_repo}" || ( -n "${GITHUB_WORKSPACE:-}" && "${GITHUB_WORKSPACE}" != "${coverage_repo}" ) || "${coverage_repo}" == "/" ]]; then
  echo "coverage storage cleanup requires the current workspace" >&2
  exit 1
fi

# 検証済みhost buildとcoverage buildの二重占有を避け、検証範囲は変えない。
coverage_script_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)"
coverage_guard="${coverage_script_root}/scripts/maintenance/cargo_guard.py"
if [[ ! -f "${coverage_guard}" ]]; then
  echo "guarded Cargo cleanup entrypoint is missing: ${coverage_guard}" >&2
  exit 1
fi
df -h "${coverage_repo}"
python3 "${coverage_guard}" clean -- cargo clean \
  --manifest-path "${coverage_repo}/Cargo.toml" \
  --target-dir "${coverage_repo}/target"
df -h "${coverage_repo}"
