#!/usr/bin/env python3
"""Admit only the immutable v0.7.0 recovery candidate."""

from __future__ import annotations

import argparse
import json
import subprocess
import tomllib
from pathlib import Path


EXPECTED_REPOSITORY = "HiroyukiFuruno/katana-ui-core"
EXPECTED_PR_NUMBER = 163
EXPECTED_PR_HEAD_SHA = "cdfe18a0d32f2ad85054ccb39044d00dc64fb327"
EXPECTED_MERGE_SHA = "55b299399d1dee2b605db8d8b6f59ffdbd16cf0b"
EXPECTED_VERSION = "0.7.0"


def validate_pull_request(payload: object, repository: str) -> None:
    if repository != EXPECTED_REPOSITORY:
        raise ValueError("recovery repository does not match the fixed candidate")
    if not isinstance(payload, dict):
        raise ValueError("recovery pull request payload must be an object")
    expected = {
        "number": EXPECTED_PR_NUMBER,
        "state": "MERGED",
        "baseRefName": "master",
        "headRefName": "release/v0.7.0",
        "headRefOid": EXPECTED_PR_HEAD_SHA,
    }
    for field, value in expected.items():
        if payload.get(field) != value:
            raise ValueError(f"recovery pull request {field} does not match the fixed candidate")
    merge = payload.get("mergeCommit")
    if not isinstance(merge, dict) or merge.get("oid") != EXPECTED_MERGE_SHA:
        raise ValueError("recovery pull request merge commit does not match the fixed candidate")


def validate_source(source: Path) -> None:
    revision = subprocess.check_output(("git", "rev-parse", "HEAD"), cwd=source, text=True).strip()
    if revision != EXPECTED_MERGE_SHA:
        raise ValueError("recovery source revision does not match the fixed candidate")
    manifest = tomllib.loads((source / "Cargo.toml").read_text(encoding="utf-8"))
    version = manifest.get("workspace", {}).get("package", {}).get("version")
    if version != EXPECTED_VERSION:
        raise ValueError("recovery source version does not match the fixed candidate")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pull-request", type=Path, required=True)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--repository", required=True)
    args = parser.parse_args()
    try:
        validate_pull_request(json.loads(args.pull_request.read_text(encoding="utf-8")), args.repository)
        validate_source(args.source.resolve())
    except (OSError, ValueError, json.JSONDecodeError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
    print(f"v0.7.0 recovery candidate verified: {EXPECTED_MERGE_SHA}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
