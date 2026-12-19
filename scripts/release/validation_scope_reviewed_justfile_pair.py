from __future__ import annotations
import hashlib
from copy import deepcopy
import subprocess
import tomllib
from collections.abc import Sequence
from validation_scope_context import (
    DOCUMENTATION_OPENSPEC,
    DOCUMENTATION_PROSE_FILES,
    DOCUMENTATION_ROOT_FILES,
    JUSTFILE_TEST_ADDITION,
    RELEASE_METADATA_LOCK_PACKAGES,
    REVIEWED_JUSTFILE_PAIR,
    REVIEWED_READINESS_PAIR,
    SEMVER,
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
