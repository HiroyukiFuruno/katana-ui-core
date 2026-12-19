from __future__ import annotations
import importlib.util
from pathlib import Path


REPO = Path(__file__).resolve().parents[2]
SCRIPT = REPO / "scripts/coverage/prepare-ci-storage.sh"
CONTAINER_ENTRYPOINT = REPO / "scripts/coverage/run-in-container.sh"
RELEASE_PREFLIGHT = REPO / ".github/workflows/release-preflight.yml"
STRICT_COVERAGE = REPO / "scripts/run-strict-coverage.sh"
VOLUMES_PATH = REPO / "scripts/coverage/volumes.py"
VOLUMES_SPEC = importlib.util.spec_from_file_location("coverage_volumes", VOLUMES_PATH)
assert VOLUMES_SPEC and VOLUMES_SPEC.loader
VOLUMES = importlib.util.module_from_spec(VOLUMES_SPEC)
VOLUMES_SPEC.loader.exec_module(VOLUMES)
RUNNER_STORAGE = REPO / "scripts/ci/reclaim-coverage-runner-storage.sh"
ANDROID_RECLAIM = REPO / "scripts/ci/reclaim-github-runner-android-sdk.py"
ANDROID_SPEC = importlib.util.spec_from_file_location("reclaim_android_sdk", ANDROID_RECLAIM)
assert ANDROID_SPEC and ANDROID_SPEC.loader
ANDROID = importlib.util.module_from_spec(ANDROID_SPEC)
ANDROID_SPEC.loader.exec_module(ANDROID)
ADMISSION_PATH = REPO / "scripts/release/assert-full-gate-admission.py"
ADMISSION_SPEC = importlib.util.spec_from_file_location("assert_full_gate_admission", ADMISSION_PATH)
assert ADMISSION_SPEC and ADMISSION_SPEC.loader
ADMISSION = importlib.util.module_from_spec(ADMISSION_SPEC)
ADMISSION_SPEC.loader.exec_module(ADMISSION)
