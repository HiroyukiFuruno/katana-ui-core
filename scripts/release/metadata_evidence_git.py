from __future__ import annotations
import copy
import re
import subprocess
import tomllib
from pathlib import Path
from metadata_evidence_context import (
    LOCK_PACKAGES,
    RUNTIME_VERSION_NON_PRODUCT_PATHS,
    RUNTIME_VERSION_TOKEN,
    SEMVER,
)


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
