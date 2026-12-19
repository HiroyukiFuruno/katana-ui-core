from __future__ import annotations
import argparse
import copy
import subprocess
import sys
from collections.abc import Sequence
from pathlib import Path
from metadata_evidence_context import LOCK_PATH, MANIFEST_PATH, VERSION_PATHS
from metadata_evidence_git import (
    load_toml,
    lock_versions,
    nested_string,
    next_patch,
    normalize_lock,
    replace_nested,
    revision,
    runtime_version_effect,
    tree_blobs,
)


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
