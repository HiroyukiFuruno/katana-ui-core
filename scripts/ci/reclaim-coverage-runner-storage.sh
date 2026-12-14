#!/usr/bin/env bash
set -euo pipefail

if [[ "${GITHUB_ACTIONS:-}" != "true" ]]; then
  echo "coverage runner storage reclamation requires GitHub-hosted CI" >&2
  exit 1
fi

storage_path="${1:-/}"
if [[ "${storage_path}" != /* || "${storage_path}" == "/" ]]; then
  echo "coverage runner storage path must be a non-root absolute path" >&2
  exit 1
fi

before_kib="$(df -Pk "${storage_path}" | awk 'NR == 2 { print $4 }')"
if [[ ! "${before_kib}" =~ ^[0-9]+$ ]]; then
  echo "unable to measure coverage runner storage before reclamation" >&2
  exit 75
fi
host_floor_gib="${KUC_COVERAGE_HOST_MIN_FREE_GIB:-80}"
container_floor_gib="${KUC_COVERAGE_MIN_FREE_GIB:-80}"
if [[ ! "${host_floor_gib}" =~ ^[1-9][0-9]*$ || ! "${container_floor_gib}" =~ ^[1-9][0-9]*$ ]]; then
  echo "coverage free-space floors must be positive integers" >&2
  exit 1
fi
coverage_floor_gib="${host_floor_gib}"
if ((container_floor_gib > coverage_floor_gib)); then
  coverage_floor_gib="${container_floor_gib}"
fi
# 計測用イメージ構築後も開始時の 80 GiB を確保できるよう余裕を設ける。
coverage_phase_headroom_gib=8
minimum_free_kib="$(((coverage_floor_gib + coverage_phase_headroom_gib) * 1024 * 1024))"

if ! command -v docker >/dev/null 2>&1; then
  echo "coverage runner storage reclamation requires Docker" >&2
  exit 75
fi

# KUC は Android target を使わないため、hosted runner の未使用 SDK だけを回収する。
python3 scripts/ci/reclaim-github-runner-android-sdk.py --repo "${GITHUB_WORKSPACE:-$(pwd)}"

# coverage の開始前だけ、実行中 volume と証跡を触らず再生成可能な builder cache を回収する。
docker builder prune --all --force

# GitHub-hosted runner の apt archive は再生成可能で、coverage の入力や証跡ではない。
if command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
  sudo apt-get clean
fi

after_kib="$(df -Pk "${storage_path}" | awk 'NR == 2 { print $4 }')"
if [[ ! "${after_kib}" =~ ^[0-9]+$ ]]; then
  echo "unable to measure coverage runner storage after reclamation" >&2
  exit 75
fi
printf 'coverage runner storage: before_kib=%s after_kib=%s reclaimed_kib=%s host_floor_gib=%s container_floor_gib=%s effective_floor_gib=%s phase_headroom_gib=%s required_kib=%s\n' \
  "${before_kib}" "${after_kib}" "$((after_kib - before_kib))" "${host_floor_gib}" "${container_floor_gib}" "${coverage_floor_gib}" \
  "${coverage_phase_headroom_gib}" "${minimum_free_kib}"
if ((after_kib < minimum_free_kib)); then
  echo "coverage runner storage reclamation left less than the configured floor plus phase headroom" >&2
  exit 75
fi
