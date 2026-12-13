#!/usr/bin/env bash
set -euo pipefail

export KUC_BUILD_MIN_FREE_GIB="${KUC_NATIVE_MIN_FREE_GIB:-2}"
exec bash scripts/maintenance/run-resource-command.sh "$1" "$2" \
  python3 scripts/storybook_native_window_probe.py --matrix --output-dir target/manual-ui-probe/native-matrix-release
