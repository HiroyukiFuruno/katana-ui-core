#!/usr/bin/env python3
"""Verify that the requested release version follows the published release line."""
from __future__ import annotations
import sys
from pathlib import Path

module_dir = str(Path(__file__).resolve().parent)
if module_dir not in sys.path:
    sys.path.insert(0, module_dir)

from verify_release_target_latest_stable_version_from_tags import (
    corrective_release_note_path,
    fail,
    has_documented_corrective_release,
    latest_stable_version,
    latest_stable_version_from_tags,
    main,
    verify,
)
from verify_release_target_no_stable_release_error import (
    NoStableReleaseError,
    StableVersion,
    github_api_request_json,
    github_release_payload,
    github_request_headers,
    github_stable_version_from_payload,
    parse_args,
    stable_version_from_tag,
)


if __name__ == "__main__":
    raise SystemExit(main())
