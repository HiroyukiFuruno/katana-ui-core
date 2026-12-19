from __future__ import annotations
import importlib.util
import re
import sys
from pathlib import Path


REPO = Path(__file__).resolve().parents[2]
EVIDENCE_MODULE_PATH = Path(__file__).with_name("verify-reusable-release-evidence.py")
SPEC = importlib.util.spec_from_file_location("verify_reusable_release_evidence", EVIDENCE_MODULE_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("could not load reusable release evidence module")
EVIDENCE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = EVIDENCE
SPEC.loader.exec_module(EVIDENCE)
SCHEMA_VERSION = 1
KIND = "katana-ui-core/split-gate-evidence"
FINAL_SCHEMA_VERSION = EVIDENCE.SCHEMA_VERSION
SHA = re.compile(r"^[0-9a-f]{40,64}$")
COVERAGE_ENVIRONMENT_FIELDS = frozenset(
    {
        "os",
        "arch",
        "rustc",
        "just",
        "cargo_llvm_cov",
        "runner_image_os",
        "runner_image_version",
        "os_release",
        "xvfb_path",
        "ffmpeg_version",
        "native_packages",
        "emoji_font_sha256",
        "mono_font_sha256",
        "coverage_image_runtime_id",
    }
)
NONCOVERAGE_ENVIRONMENT_FIELDS = frozenset({"rustc", "cargo", "just"})
COMMON_ENVIRONMENT_FIELDS = frozenset({"rustc", "just"})
