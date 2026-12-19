from __future__ import annotations
import argparse
from pathlib import Path
import subprocess
import sys
from collections.abc import Sequence
from validation_scope_context import (
    AUTOMATION_FILES,
    RELEASE_METADATA_PATHS,
    SCOPED_TESTS_BY_SOURCE,
    SHA,
)
from validation_scope_reviewed_justfile_pair import (
    documentation_path,
    git_file_at_revision,
    justfile_change_is_scoped,
    parsed_raw,
    readiness_change_is_scoped,
    release_metadata_contents_are_scoped,
    staged_justfile_change_is_scoped,
)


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
