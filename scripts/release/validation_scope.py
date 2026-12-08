#!/usr/bin/env python3
"""Fail-closed classifier for non-product recovery PR validation."""

from __future__ import annotations

import argparse
import hashlib
from copy import deepcopy
from pathlib import Path
import re
import subprocess
import sys
import tomllib
from collections.abc import Sequence


# The mapping is deliberately finite. Cargo inputs, product source, fixtures,
# feature declarations, ordinary tests, and all unknown files require full CI.
SCOPED_TESTS_BY_SOURCE: dict[str, tuple[str, ...]] = {
    "ci/local-verification.json": ("scripts/test_verification_state.py",),
    "CHANGELOG.md": ("scripts/assert-kuc-release-readiness.py",),
    ".githooks/pre-commit": ("scripts/test_hook_policy.py",),
    ".githooks/pre-push": ("scripts/test_hook_policy.py",),
    ".github/workflows/test-and-build.yml": ("scripts/test_pr_ci_full_gate.py",),
    ".github/workflows/native-ime-contract.yml": ("scripts/test_native_ime_contract_ci.py",),
    ".github/workflows/release.yml": (
        "scripts/test_assert_v070_recovery.py",
        "scripts/test_publication_admission.py",
    ),
    ".github/workflows/release-preflight.yml": ("scripts/test_coverage_ci_storage.py",),
    ".github/workflows/coverage-performance-probe.yml": ("scripts/test_strict_coverage_measure.py",),
    ".github/workflows/metadata-attestation-admission.yml": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    "docs/release.md": ("scripts/assert-kuc-release-readiness.py",),
    "Justfile": (
        "scripts/test_assert_v070_recovery.py",
        "scripts/test_native_ime_contract_ci.py",
        "scripts/test_release_validation_scope.py",
        "scripts/test_scoped_ci_contract.py",
    ),
    "scripts/release/assert-full-gate-admission.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/release/assert-v070-recovery.py": ("scripts/test_assert_v070_recovery.py",),
    "scripts/release/assert-publication-admission.py": ("scripts/test_publication_admission.py",),
    "scripts/release/ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/release/check-scoped-validation.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/release/ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/test_ci_head_reuse.py": ("scripts/test_ci_head_reuse.py",),
    "scripts/release/package-native-ime-tools.py": ("scripts/test_package_native_ime_tools.py",),
    "scripts/release/validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/coverage/measure-strict-coverage.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/test_metadata_evidence.py": ("scripts/test_metadata_evidence.py",),
    "scripts/release/metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_metadata_attestation.py": ("scripts/test_metadata_attestation.py",),
    "scripts/test_strict_coverage_measure.py": ("scripts/test_strict_coverage_measure.py",),
    "scripts/release/verification_state.py": (
        "scripts/test_verification_state.py",
        "scripts/test_receipt_refresh.py",
        "scripts/test_receipt_refresh_subprocess.py",
        "scripts/test_review_admission_wait.py",
    ),
    "scripts/hooks/kuc-hook-dispatcher.sh": ("scripts/test_hook_policy.py",),
    "scripts/hooks/pre_commit_scope.py": ("scripts/test_hook_policy.py",),
    "scripts/test_hook_policy.py": ("scripts/test_hook_policy.py",),
    "scripts/test_kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-kuc-release-readiness.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/test_release_readiness_routing.py": ("scripts/test_release_readiness_routing.py",),
    "scripts/kuc_guardrails.py": ("scripts/test_kuc_guardrails.py",),
    "scripts/assert-strict-coverage-lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/test_assert_strict_coverage_lcov.py": ("scripts/test_assert_strict_coverage_lcov.py",),
    "scripts/run-strict-coverage.sh": ("scripts/test_strict_coverage_measure.py", "scripts/test_coverage_xvfb.py"),
    "scripts/release/metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/test_metadata_pipeline.py": ("scripts/test_metadata_pipeline.py",),
    "scripts/release/trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py", "scripts/test_trusted_metadata_verification.py"),
    "scripts/release/scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_scope_receipt.py": ("scripts/test_scope_receipt.py",),
    "scripts/test_trusted_metadata_admission.py": ("scripts/test_trusted_metadata_admission.py",),
    "scripts/test_trusted_metadata_verification.py": ("scripts/test_trusted_metadata_verification.py",),
    "scripts/release/verify-reusable-release-evidence.py": (
        "scripts/test_verify_reusable_release_evidence.py",
    ),
    "scripts/test_ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
    "scripts/test_coverage_ci_storage.py": ("scripts/test_coverage_ci_storage.py",),
    "scripts/test_assert_v070_recovery.py": ("scripts/test_assert_v070_recovery.py",),
    "scripts/test_package_native_ime_tools.py": ("scripts/test_package_native_ime_tools.py",),
    "scripts/test_native_ime_contract_ci.py": ("scripts/test_native_ime_contract_ci.py",),
    "scripts/test_pr_ci_full_gate.py": ("scripts/test_pr_ci_full_gate.py",),
    "scripts/test_publication_admission.py": ("scripts/test_publication_admission.py",),
    "scripts/test_receipt_refresh.py": ("scripts/test_receipt_refresh.py",),
    "scripts/test_receipt_refresh_subprocess.py": ("scripts/test_receipt_refresh_subprocess.py",),
    "scripts/test_release_validation_scope.py": ("scripts/test_release_validation_scope.py",),
    "scripts/test_review_admission_wait.py": ("scripts/test_review_admission_wait.py",),
    "scripts/test_scoped_ci_contract.py": ("scripts/test_scoped_ci_contract.py",),
    "scripts/test_verification_state.py": ("scripts/test_verification_state.py",),
    "scripts/test_verify_reusable_release_evidence.py": ("scripts/test_verify_reusable_release_evidence.py",),
}
AUTOMATION_FILES = frozenset(SCOPED_TESTS_BY_SOURCE)
# Human-facing prose and standard OpenSpec rule documents receive the existing
# non-product governance checks. Release evidence/manifests, executable inputs,
# tool/CI configuration, and unknown documents are deliberately not admitted.
DOCUMENTATION_ROOT_FILES = frozenset({"README.md", "README.ja.md", "CONTRIBUTING.md", "CONTRIBUTING.ja.md", "AGENTS.md"})
DOCUMENTATION_PROSE_FILES = frozenset({
    "docs/guide.md", "docs/directory-structure.md", "docs/selection-dialogs.md",
    "docs/ui-selection-snapshots.md", "docs/context-menu-enabled-resolver.md",
    "docs/live-unicode-observation.md", "docs/tab-strip-host-proposals.md",
    "docs/tab-strip-and-query-policies.md", "openspec/changes/README.md", "openspec/specs/README.md",
})
DOCUMENTATION_OPENSPEC = re.compile(
    r"openspec/(?:specs/[A-Za-z0-9_-]+/spec\.md|"
    r"changes/(?:archive/)?[A-Za-z0-9_-]+/(?:proposal\.md|design\.md|tasks\.md|specs/[A-Za-z0-9_-]+/spec\.md))"
)
SHA = re.compile(r"[0-9a-f]{40}")
REVIEWED_JUSTFILE_PAIR = (
    "37d6a9e81826a7578a14f424a9a2b110827661113081f8f557cec5a07bb975e4",
    "d67fd67676c9e843d8cedaacd5d22e19879650b13426d61660585028b0b50129",
)
REVIEWED_READINESS_PAIR = (
    "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5",
    "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac",
)


def reviewed_justfile_pair(git: Sequence[str], before: str, after: str) -> bool:
    try:
        contents = [subprocess.check_output([*git, "show", spec], stderr=subprocess.DEVNULL) for spec in (before, after)]
    except subprocess.CalledProcessError:
        return False
    return tuple(hashlib.sha256(content).hexdigest() for content in contents) == REVIEWED_JUSTFILE_PAIR


def readiness_change_is_scoped(git: Sequence[str], before: str, after: str) -> bool:
    path = "scripts/assert-kuc-release-readiness.py"
    try:
        contents = [subprocess.check_output([*git, "show", f"{rev}:{path}"], stderr=subprocess.DEVNULL) for rev in (before, after)]
    except subprocess.CalledProcessError:
        return False
    digests = tuple(hashlib.sha256(content).hexdigest() for content in contents)
    return digests[0] == digests[1] or digests == REVIEWED_READINESS_PAIR
JUSTFILE_TEST_ADDITION = re.compile(
    r"^\+    python3 scripts/test_(?:native_ime_contract_ci|assert_v070_recovery|release_validation_scope|scoped_ci_contract)\.py$"
)
RELEASE_METADATA_PATHS = frozenset({"Cargo.toml", "Cargo.lock"})
RELEASE_METADATA_LOCK_PACKAGES = frozenset({
    "katana-ui-core",
    "katana-ui-core-native-ime-evidence",
    "katana-ui-core-storybook",
})
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")


def justfile_change_is_scoped(git: Sequence[str], base: str, head: str) -> bool:
    """Permit only the two local regression invocations added for recovery CI."""
    if reviewed_justfile_pair(git, f"{base}:Justfile", f"{head}:Justfile"):
        return True
    patch = subprocess.check_output(
        [*git, "diff", "--unified=0", "--no-ext-diff", "--no-renames", base, head, "--", "Justfile"],
        text=True,
    )
    for line in patch.splitlines():
        if line.startswith(("diff --git ", "index ", "@@", "--- ", "+++ ")):
            continue
        if JUSTFILE_TEST_ADDITION.fullmatch(line):
            continue
        return False
    return True


def staged_justfile_change_is_scoped(git: Sequence[str]) -> bool:
    if reviewed_justfile_pair(git, "HEAD:Justfile", ":Justfile"):
        return True
    patch = subprocess.check_output(
        [*git, "diff", "--cached", "--unified=0", "--no-ext-diff", "--no-renames", "--", "Justfile"],
        text=True,
    )
    for line in patch.splitlines():
        if line.startswith(("diff --git ", "index ", "@@", "--- ", "+++ ")):
            continue
        if JUSTFILE_TEST_ADDITION.fullmatch(line):
            continue
        return False
    return True


def documentation_path(path: str) -> bool:
    return path in DOCUMENTATION_ROOT_FILES or path in DOCUMENTATION_PROSE_FILES or DOCUMENTATION_OPENSPEC.fullmatch(path) is not None


def parsed_raw(raw: bytes) -> list[tuple[bytes, bytes, bytes, bytes, bytes, str]]:
    rows = raw.removesuffix(b"\0").split(b"\0")
    return [
        (*meta[1:].split(), path.decode("utf-8", "surrogateescape"))
        for meta, path in zip(rows[::2], rows[1::2], strict=True)
    ]


def next_patch_version(before: object, after: object) -> bool:
    if not isinstance(before, str) or not isinstance(after, str):
        return False
    previous = SEMVER.fullmatch(before)
    current = SEMVER.fullmatch(after)
    return bool(
        previous
        and current
        and previous.group(1) == current.group(1)
        and previous.group(2) == current.group(2)
        and int(current.group(3)) == int(previous.group(3)) + 1
    )


def workspace_versions(document: object) -> tuple[str, str] | None:
    if not isinstance(document, dict):
        return None
    try:
        package_version = document["workspace"]["package"]["version"]
        dependency_version = document["workspace"]["dependencies"]["katana-ui-core"]["version"]
    except (KeyError, TypeError):
        return None
    return (package_version, dependency_version) if isinstance(package_version, str) and isinstance(dependency_version, str) else None


def lock_versions(document: object) -> dict[str, str] | None:
    if not isinstance(document, dict) or not isinstance(document.get("package"), list):
        return None
    versions: dict[str, str] = {}
    for package in document["package"]:
        if not isinstance(package, dict) or package.get("name") not in RELEASE_METADATA_LOCK_PACKAGES:
            continue
        name = package["name"]
        version = package.get("version")
        if name in versions or not isinstance(version, str):
            return None
        versions[name] = version
    return versions if set(versions) == RELEASE_METADATA_LOCK_PACKAGES else None


def release_metadata_contents_are_scoped(
    before_manifest: bytes, after_manifest: bytes, before_lock: bytes, after_lock: bytes,
) -> bool:
    """Accept exactly one synchronized workspace patch-version transition."""
    try:
        old_manifest = tomllib.loads(before_manifest.decode("utf-8"))
        new_manifest = tomllib.loads(after_manifest.decode("utf-8"))
        old_lock = tomllib.loads(before_lock.decode("utf-8"))
        new_lock = tomllib.loads(after_lock.decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError):
        return False
    old_versions = workspace_versions(old_manifest)
    new_versions = workspace_versions(new_manifest)
    old_lock_versions = lock_versions(old_lock)
    new_lock_versions = lock_versions(new_lock)
    if (
        old_versions is None or new_versions is None
        or old_lock_versions is None or new_lock_versions is None
        or old_versions[0] != old_versions[1] or new_versions[0] != new_versions[1]
        or not next_patch_version(old_versions[0], new_versions[0])
        or any(old_lock_versions[name] != old_versions[0] or new_lock_versions[name] != new_versions[0]
               for name in RELEASE_METADATA_LOCK_PACKAGES)
    ):
        return False

    normalized_manifest = deepcopy(new_manifest)
    normalized_manifest["workspace"]["package"]["version"] = old_versions[0]
    normalized_manifest["workspace"]["dependencies"]["katana-ui-core"]["version"] = old_versions[1]
    normalized_lock = deepcopy(new_lock)
    for package in normalized_lock["package"]:
        if package.get("name") in RELEASE_METADATA_LOCK_PACKAGES:
            package["version"] = old_lock_versions[package["name"]]
    return normalized_manifest == old_manifest and normalized_lock == old_lock


def git_file_at_revision(git: Sequence[str], revision: str, path: str) -> bytes:
    return subprocess.check_output([*git, "show", f"{revision}:{path}"])


def release_metadata_change_is_scoped(git: Sequence[str], base: str, head: str, raw: bytes) -> bool:
    """Permit exactly a synchronized, metadata-only patch bump."""
    entries = parsed_raw(raw)
    paths = {filename for *_, filename in entries}
    if paths != RELEASE_METADATA_PATHS:
        return False
    for old_mode, new_mode, _, _, status, filename in entries:
        if filename not in RELEASE_METADATA_PATHS:
            return False
        if status != b"M" or old_mode != b"100644" or new_mode != b"100644":
            return False
    return release_metadata_contents_are_scoped(
        git_file_at_revision(git, base, "Cargo.toml"),
        git_file_at_revision(git, head, "Cargo.toml"),
        git_file_at_revision(git, base, "Cargo.lock"),
        git_file_at_revision(git, head, "Cargo.lock"),
    )


def scope_from_raw(raw: bytes, justfile_is_scoped: bool) -> str:
    if not raw:
        return "full"
    parsed = parsed_raw(raw)
    if all(
        filename and documentation_path(filename)
        and (status == b"M" and old_mode == b"100644" or status == b"A" and old_mode == b"000000")
        and new_mode == b"100644"
        for old_mode, new_mode, _, _, status, filename in parsed
    ):
        return "documentation"
    if any(documentation_path(filename) for *_, filename in parsed):
        return "full"
    for old_mode, new_mode, _, _, status, filename in parsed:
        if status not in {b"A", b"M"} or new_mode not in {b"100644", b"100755"}:
            return "full"
        if old_mode not in {b"000000", new_mode} or filename not in SCOPED_TESTS_BY_SOURCE:
            return "full"
        if filename == "Justfile" and not justfile_is_scoped:
            return "full"
    return "automation"


def scope(repo: Path, base: str, head: str) -> str:
    if SHA.fullmatch(base) is None or SHA.fullmatch(head) is None:
        raise ValueError("validation scope requires full base and head SHAs")
    git = ["git", "--no-replace-objects", "-C", str(repo)]
    if set(SCOPED_TESTS_BY_SOURCE) != AUTOMATION_FILES:
        return "full"
    ancestor = subprocess.run([*git, "merge-base", "--is-ancestor", base, head], check=False)
    if ancestor.returncode == 1:
        return "full"
    ancestor.check_returncode()
    raw = subprocess.check_output(
        [*git, "diff", "--raw", "--no-ext-diff", "--no-renames", "-z", base, head, "--"]
    )
    if b"scripts/assert-kuc-release-readiness.py\0" in raw and not readiness_change_is_scoped(git, base, head):
        return "full"
    if release_metadata_change_is_scoped(git, base, head, raw):
        return "release-metadata"
    return scope_from_raw(raw, justfile_change_is_scoped(git, base, head))


def staged_scope(repo: Path) -> str:
    git = ["git", "--no-replace-objects", "-C", str(repo)]
    if set(SCOPED_TESTS_BY_SOURCE) != AUTOMATION_FILES:
        return "full"
    raw = subprocess.check_output(
        [*git, "diff", "--cached", "--raw", "--no-ext-diff", "--no-renames", "-z", "--"]
    )
    if b"scripts/assert-kuc-release-readiness.py\0" in raw and not readiness_change_is_scoped(git, "HEAD", ""):
        return "full"
    if raw and any(path == "ci/local-verification.json" for *_, path in parsed_raw(raw)):
        return "full"
    return scope_from_raw(raw, staged_justfile_change_is_scoped(git))


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--base")
    parser.add_argument("--head")
    parser.add_argument("--staged", action="store_true")
    args = parser.parse_args(argv)
    try:
        if args.staged:
            if args.base is not None or args.head is not None:
                raise ValueError("--staged cannot be combined with --base or --head")
            result = staged_scope(args.repo)
        elif args.base is not None and args.head is not None:
            result = scope(args.repo, args.base, args.head)
        else:
            raise ValueError("validation scope requires --staged or both --base and --head")
        print(result)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"validation scope failed: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
