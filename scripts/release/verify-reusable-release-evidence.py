#!/usr/bin/env python3
"""Create and fail-closed verify CI evidence for an identical release-check input."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from verify_reusable_release_evidence_context import (
    COVERAGE_RUNTIME_ID_PATTERN,
    EMOJI_FONT,
    EXCLUDED_PREFIXES,
    MONO_FONT,
    NATIVE_PACKAGES,
    SCHEMA_VERSION,
    TRUSTED_HEAD_PREFIX,
    TRUSTED_ISSUER,
    TRUSTED_WORKFLOW,
)
from verify_reusable_release_evidence_environment_identity import (
    environment_identity,
    evidence,
    main,
    parse_time,
    reuse_failures,
)
from verify_reusable_release_evidence_utc_now import (
    command,
    content_digest,
    content_digest_at_revision,
    coverage_image_runtime_identity,
    iso,
    os_release_identity,
    package_identity,
    required_command,
    required_environment,
    required_file_digest,
    utc_now,
)


if __name__ == "__main__":
    raise SystemExit(main())
