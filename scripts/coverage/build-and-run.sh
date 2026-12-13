#!/usr/bin/env bash
set -euo pipefail

image="$1"
host_min_free_gib="${KUC_COVERAGE_HOST_MIN_FREE_GIB:-80}"
python3 scripts/maintenance/resource_admission.py --path "$2" --jobs "$3" \
  --minimum-free-gib "${host_min_free_gib}"
if [[ "$(uname -s)" == "Darwin" && -d "${HOME}/.colima" ]]; then
  python3 scripts/maintenance/resource_admission.py --path "${HOME}/.colima" --jobs "$3" \
    --minimum-free-gib "${host_min_free_gib}"
fi
if [[ "$(uname -s)" == "Linux" ]]; then
  docker_root="$(docker info --format '{{.DockerRootDir}}')"
  if [[ "${docker_root}" != /* || ! -d "${docker_root}" ]]; then
    echo "KUC resource admission refused: Docker storage path is not accessible on this host: ${docker_root}" >&2
    exit 75
  fi
  python3 scripts/maintenance/resource_admission.py --path "${docker_root}" --jobs "$3" \
    --minimum-free-gib "${host_min_free_gib}"
fi
for extra_path in "${KUC_COVERAGE_HOST_TARGET_DIR:-}" "${KUC_COVERAGE_LOG_DIR:-}"; do
  if [[ -n "${extra_path}" ]]; then
    if [[ "${extra_path}" != /* || "${extra_path}" == "/" ]]; then
      echo "coverage target and log paths must be non-root absolute paths" >&2
      exit 1
    fi
    mkdir -p "${extra_path}"
    python3 scripts/maintenance/resource_admission.py --path "${extra_path}" --jobs "$3" \
      --minimum-free-gib "${KUC_COVERAGE_MIN_FREE_GIB:-80}"
  fi
done
docker build --tag "${image}" --file scripts/coverage/Dockerfile scripts/coverage
exec bash scripts/coverage/run-container.sh "$@"
