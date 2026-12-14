#!/usr/bin/env python3
"""GitHub-hosted Linux runner の未使用 Android SDK を安全に回収する。"""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import re
import subprocess
import sys

ANDROID_PATH = Path("/usr/local/lib/android")
ANDROID_USE = re.compile(r"android|ANDROID_HOME|ANDROID_SDK_ROOT|sdkmanager|adb", re.IGNORECASE)


def strict_coverage_uses_android(repo: Path) -> bool:
    workflow = repo / ".github" / "workflows" / "release-preflight.yml"
    if not workflow.is_file():
        return False
    source = workflow.read_text(encoding="utf-8", errors="replace")
    match = re.search(r"^  strict-coverage:\n(?P<body>.*?)(?=^  [a-z0-9][a-z0-9_-]*:\n|\Z)", source, re.MULTILINE | re.DOTALL)
    if match and ANDROID_USE.search(match.group("body")):
        return True
    dependencies = [repo / "Justfile", repo / "scripts/run-strict-coverage.sh"]
    dependencies.extend((repo / "scripts/coverage").glob("*.sh"))
    return any(ANDROID_USE.search(path.read_text(encoding="utf-8", errors="replace")) for path in dependencies if path.is_file())


def tree_size(path: Path) -> int:
    total = 0
    for root, directories, files in os.walk(path, followlinks=False):
        root_path = Path(root)
        for name in directories + files:
            candidate = root_path / name
            if candidate.is_symlink() and not candidate.resolve().is_relative_to(path):
                raise RuntimeError(f"Android SDK contains an external symlink: {candidate}")
        total += sum((root_path / name).stat().st_size for name in files)
    return total


def reclaim(repo: Path, sdk_path: Path = ANDROID_PATH, run_command=subprocess.run) -> int:
    if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted" or os.environ.get("RUNNER_OS") != "Linux":
        print("Android SDK reclamation requires a GitHub-hosted Linux runner", file=sys.stderr)
        return 1
    if strict_coverage_uses_android(repo):
        print("Android SDK reclamation refused: workflow references Android tooling", file=sys.stderr)
        return 75
    if not sdk_path.exists():
        print("Android SDK reclamation: path absent; reclaimed_bytes=0")
        return 0
    if sdk_path.is_symlink() or not sdk_path.is_dir():
        print("Android SDK reclamation refused: path is not a real directory", file=sys.stderr)
        return 75
    try:
        before = tree_size(sdk_path)
    except (OSError, RuntimeError) as error:
        print(f"Android SDK reclamation refused: {error}", file=sys.stderr)
        return 75
    result = run_command(
        ["sudo", "-n", "rm", "-rf", "--one-file-system", str(sdk_path)],
        check=False,
        text=True,
        capture_output=True,
    )
    if result.returncode != 0:
        print("Android SDK reclamation refused: privileged removal failed", file=sys.stderr)
        return 75
    if sdk_path.exists():
        print("Android SDK reclamation refused: path remains after removal", file=sys.stderr)
        return 75
    print(f"Android SDK reclamation: reclaimed_bytes={before}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    args = parser.parse_args()
    return reclaim(args.repo.resolve())


if __name__ == "__main__":
    raise SystemExit(main())
