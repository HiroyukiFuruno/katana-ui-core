#!/usr/bin/env python3
"""Fail-closed classifier for non-product recovery PR validation."""

from __future__ import annotations

import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import sys
from collections.abc import Sequence


# The mapping is deliberately finite. Cargo inputs, product source, fixtures,
# feature declarations, ordinary tests, and all unknown files require full CI.
SCOPED_TESTS_BY_SOURCE: dict[str, tuple[str, ...]] = {
    ".githooks/pre-commit": ("scripts/test_hook_policy.py",),
    ".githooks/pre-push": ("scripts/test_hook_policy.py",),
    ".github/workflows/test-and-build.yml": ("scripts/test_pr_ci_full_gate.py",),
    ".github/workflows/native-ime-contract.yml": ("scripts/test_native_ime_contract_ci.py",),
    ".github/workflows/release.yml": (
        "scripts/test_assert_v070_recovery.py",
        "scripts/test_publication_admission.py",
    ),
    ".github/workflows/release-preflight.yml": ("scripts/test_coverage_ci_storage.py",),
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
    "scripts/release/verify-reusable-release-evidence.py": (
        "scripts/test_verify_reusable_release_evidence.py",
    ),
    "scripts/test_ci_verification_state.py": ("scripts/test_ci_verification_state.py",),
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
DOCUMENTATION_ROOT_FILES = frozenset({"README.md", "README.ja.md", "AGENTS.md"})
DOCUMENTATION_METADATA_SUFFIXES = frozenset({".json", ".md", ".mdx", ".rst", ".txt", ".yaml", ".yml"})
SHA = re.compile(r"[0-9a-f]{40}")
REVIEWED_JUSTFILE_PAIR = (
    "7355db4e3fa00deb33d0f02392a305d45fac4c5f0c0bb7669ffe89ea15824ce6",
    "37d6a9e81826a7578a14f424a9a2b110827661113081f8f557cec5a07bb975e4",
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
    if path in DOCUMENTATION_ROOT_FILES:
        return True
    suffix = Path(path).suffix.lower()
    if path.startswith((".codex/", ".agents/")):
        return suffix == ".md"
    return path.startswith(("docs/", "openspec/")) and suffix in DOCUMENTATION_METADATA_SUFFIXES


def scope_from_raw(raw: bytes, justfile_is_scoped: bool) -> str:
    if not raw:
        return "full"
    rows = raw.removesuffix(b"\0").split(b"\0")
    parsed = [
        (*meta[1:].split(), path.decode("utf-8", "surrogateescape"))
        for meta, path in zip(rows[::2], rows[1::2], strict=True)
    ]
    if all(
        filename and documentation_path(filename)
        and status in {b"A", b"M", b"D"}
        and old_mode in {b"000000", b"100644", b"100755"}
        and new_mode in {b"000000", b"100644", b"100755"}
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
