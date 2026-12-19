from __future__ import annotations
from pathlib import Path


SCHEMA_VERSION = 4
TRUSTED_ISSUER = "github-actions"
TRUSTED_WORKFLOW = ".github/workflows/release-preflight.yml"
TRUSTED_HEAD_PREFIX = "release/v"
EXCLUDED_PREFIXES = ("ci/release-evidence/",)
NATIVE_PACKAGES = (
    "ffmpeg",
    "fonts-noto-cjk",
    "fonts-noto-color-emoji",
    "fonts-noto-mono",
    "xauth",
    "xvfb",
)
EMOJI_FONT = Path("/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf")
MONO_FONT = Path("/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf")
COVERAGE_RUNTIME_ID_PATTERN = "runtime-v1:sha256:"
