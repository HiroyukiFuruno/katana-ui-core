#!/usr/bin/env python3
"""Fail-closed check for a metadata-only patch release tree delta.

This helper does not create, refresh, or attest full release evidence.  Its
caller must first verify the parent full evidence (including its source SHA,
head SHA, and workflow run) independently.  A successful result only says
that the two immutable Git trees satisfy this narrow metadata-delta contract.
"""

from __future__ import annotations

import argparse
import copy
import re
import subprocess
import sys
import tomllib
from collections.abc import Sequence
from pathlib import Path


MANIFEST_PATH = "Cargo.toml"
LOCK_PATH = "Cargo.lock"
VERSION_PATHS = (
    ("workspace", "package", "version"),
    ("workspace", "dependencies", "katana-ui-core", "version"),
)
LOCK_PACKAGES = (
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
)
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
RUNTIME_VERSION_TOKEN = b"CARGO_PKG_VERSION"
RUNTIME_VERSION_NON_PRODUCT_PATHS = frozenset((
    "scripts/release/metadata_evidence.py",
    "scripts/test_metadata_evidence.py",
))


def git(repo: Path, *args: str, text: bool = False) -> str | bytes:
    return subprocess.check_output(
        ("git", "--no-replace-objects", "-C", str(repo), *args), text=text
    )


def revision(repo: Path, value: str) -> str:
    resolved = git(repo, "rev-parse", "--verify", f"{value}^{{commit}}", text=True).strip()
    if re.fullmatch(r"[0-9a-f]{40}", resolved) is None:
        raise ValueError("base and candidate must resolve to immutable commit IDs")
    return resolved


def tree_blobs(repo: Path, commit: str) -> dict[str, tuple[str, str]]:
    raw = git(repo, "ls-tree", "-r", "-z", commit)
    blobs: dict[str, tuple[str, str]] = {}
    for entry in raw.split(b"\0"):
        if not entry:
            continue
        metadata, raw_path = entry.split(b"\t", 1)
        mode, kind, object_id = metadata.split()
        if mode not in {b"100644", b"100755"} or kind != b"blob":
            raise ValueError(f"tree contains an unsupported entry: {raw_path!r}")
        blobs[raw_path.decode("utf-8", "surrogateescape")] = (
            mode.decode("ascii"),
            object_id.decode("ascii"),
        )
    return blobs


def blob(repo: Path, commit: str, path: str) -> bytes:
    try:
        return git(repo, "show", f"{commit}:{path}")
    except subprocess.CalledProcessError as error:
        raise ValueError(f"required metadata file is missing: {path}") from error


def load_toml(repo: Path, commit: str, path: str) -> dict[str, object]:
    try:
        value = tomllib.loads(blob(repo, commit, path).decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
        raise ValueError(f"{path} is not valid UTF-8 TOML at {commit}") from error
    if not isinstance(value, dict):
        raise ValueError(f"{path} must be a TOML table")
    return value


def nested_string(document: dict[str, object], path: tuple[str, ...], label: str) -> str:
    value: object = document
    for key in path:
        if not isinstance(value, dict):
            raise ValueError(f"{label} is missing {'.'.join(path)}")
        value = value.get(key)
    if not isinstance(value, str):
        raise ValueError(f"{label} {'.'.join(path)} must be a string")
    return value


def replace_nested(document: dict[str, object], path: tuple[str, ...], value: str) -> None:
    cursor: dict[str, object] = document
    for key in path[:-1]:
        next_value = cursor.get(key)
        if not isinstance(next_value, dict):
            raise ValueError(f"cannot normalize {'.'.join(path)}")
        cursor = next_value
    cursor[path[-1]] = value


def next_patch(value: str) -> str:
    match = SEMVER.fullmatch(value)
    if match is None:
        raise ValueError(f"version is not a stable semver patch: {value!r}")
    return f"{match.group(1)}.{match.group(2)}.{int(match.group(3)) + 1}"


def lock_versions(document: dict[str, object], label: str) -> dict[str, str]:
    packages = document.get("package")
    if not isinstance(packages, list):
        raise ValueError(f"{label} package list is missing")
    values: dict[str, str] = {}
    for package in packages:
        if not isinstance(package, dict):
            raise ValueError(f"{label} contains a non-table package")
        name = package.get("name")
        if name in LOCK_PACKAGES:
            if name in values or not isinstance(package.get("version"), str):
                raise ValueError(f"{label} has an ambiguous workspace package: {name!r}")
            values[name] = package["version"]
    if set(values) != set(LOCK_PACKAGES):
        raise ValueError(f"{label} must contain exactly the three workspace packages")
    return values


def normalize_lock(document: dict[str, object], expected: str) -> dict[str, object]:
    normalized = copy.deepcopy(document)
    packages = normalized["package"]
    assert isinstance(packages, list)
    for package in packages:
        assert isinstance(package, dict)
        if package.get("name") in LOCK_PACKAGES:
            package["version"] = expected
    return normalized


def runtime_version_effect(repo: Path, commit: str) -> str | None:
    """Reject a version-only reuse if checked-in product code observes Cargo's version.

    This walks the immutable tree in one Git process.  Per-blob ``git show``
    calls make an otherwise narrow patch-release check scale with process count.
    """
    result = subprocess.run(
        (
            "git",
            "--no-replace-objects",
            "-C",
            str(repo),
            "grep",
            "-l",
            "-z",
            "-F",
            RUNTIME_VERSION_TOKEN.decode("ascii"),
            commit,
            "--",
        ),
        check=False,
        capture_output=True,
    )
    if result.returncode == 1:
        return None
    if result.returncode != 0:
        raise ValueError("cannot scan immutable tree for Cargo runtime version use")
    prefix = f"{commit}:".encode("ascii")
    for raw_path in result.stdout.split(b"\0"):
        if not raw_path:
            continue
        if not raw_path.startswith(prefix):
            raise ValueError("Git returned an unexpected runtime-version search path")
        path = raw_path.removeprefix(prefix).decode("utf-8", "surrogateescape")
        if path not in RUNTIME_VERSION_NON_PRODUCT_PATHS:
            return path
    return None


def metadata_only_failures(repo: Path, base: str, candidate: str) -> list[str]:
    """Return all detected contract violations; callers must fail on any result."""
    try:
        base_commit = revision(repo, base)
        candidate_commit = revision(repo, candidate)
        base_blobs = tree_blobs(repo, base_commit)
        candidate_blobs = tree_blobs(repo, candidate_commit)
        changed = {
            path
            for path in set(base_blobs) | set(candidate_blobs)
            if base_blobs.get(path) != candidate_blobs.get(path)
        }
        failures = [
            f"metadata reuse rejects changed product input: {path}"
            for path in sorted(changed - {MANIFEST_PATH, LOCK_PATH})
        ]
        for required in (MANIFEST_PATH, LOCK_PATH):
            if required not in base_blobs or required not in candidate_blobs:
                failures.append(f"metadata reuse requires {required} in both trees")
        if failures:
            return failures

        base_manifest = load_toml(repo, base_commit, MANIFEST_PATH)
        candidate_manifest = load_toml(repo, candidate_commit, MANIFEST_PATH)
        base_values = [nested_string(base_manifest, path, "base Cargo.toml") for path in VERSION_PATHS]
        candidate_values = [nested_string(candidate_manifest, path, "candidate Cargo.toml") for path in VERSION_PATHS]
        if len(set(base_values)) != 1:
            failures.append("base Cargo.toml version cells must agree")
        expected = next_patch(base_values[0])
        if candidate_values != [expected, expected]:
            failures.append("candidate Cargo.toml version cells must both be the next patch")
        normalized_manifest = copy.deepcopy(candidate_manifest)
        for path, value in zip(VERSION_PATHS, base_values, strict=True):
            replace_nested(normalized_manifest, path, value)
        if normalized_manifest != base_manifest:
            failures.append("Cargo.toml changes fields other than the two approved version cells")

        base_lock = load_toml(repo, base_commit, LOCK_PATH)
        candidate_lock = load_toml(repo, candidate_commit, LOCK_PATH)
        base_lock_versions = lock_versions(base_lock, "base Cargo.lock")
        candidate_lock_versions = lock_versions(candidate_lock, "candidate Cargo.lock")
        if len(set(base_lock_versions.values())) != 1 or set(base_lock_versions.values()) != {base_values[0]}:
            failures.append("base Cargo.lock workspace package versions must agree with Cargo.toml")
        if set(candidate_lock_versions.values()) != {expected}:
            failures.append("candidate Cargo.lock must update exactly the three workspace packages to the next patch")
        if normalize_lock(candidate_lock, base_values[0]) != base_lock:
            failures.append("Cargo.lock changes entries other than the three approved workspace package versions")

        runtime_path = runtime_version_effect(repo, base_commit)
        if runtime_path is not None:
            failures.append(f"metadata reuse is unsafe because product input observes CARGO_PKG_VERSION: {runtime_path}")
        return failures
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        return [f"metadata reuse validation failed closed: {error}"]


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--base", required=True)
    parser.add_argument("--candidate", required=True)
    args = parser.parse_args(argv)
    failures = metadata_only_failures(
        args.repo.resolve(), args.base, args.candidate
    )
    if failures:
        for failure in failures:
            print(f"metadata evidence rejected: {failure}", file=sys.stderr)
        return 1
    print("metadata delta accepted; parent full evidence remains required")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
