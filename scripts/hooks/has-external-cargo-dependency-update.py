#!/usr/bin/env python3
"""Return success only when a Cargo change updates an external dependency."""

from __future__ import annotations

import argparse
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any


DEPENDENCY_TABLES = {"dependencies", "dev-dependencies", "build-dependencies"}


def git_text(*args: str) -> str:
    result = subprocess.run(
        ["git", *args], text=True, capture_output=True, check=False
    )
    if result.returncode != 0:
        return ""
    return result.stdout


def changed_paths(base: str | None, head: str | None, staged: bool) -> list[str]:
    if staged:
        source = git_text("diff", "--name-only", "--cached")
    elif base is None:
        source = git_text("diff-tree", "--root", "--name-only", "--no-commit-id", "-r", head or "")
    else:
        source = git_text("diff", "--name-only", base, head or "")
    return [path for path in source.splitlines() if path]


def object_at(revision: str | None, path: str, staged: bool) -> str | None:
    if staged:
        spec = f":{path}"
    elif revision is None:
        return None
    else:
        spec = f"{revision}:{path}"
    result = subprocess.run(["git", "show", spec], text=True, capture_output=True, check=False)
    return result.stdout if result.returncode == 0 else None


def toml(source: str | None) -> dict[str, Any] | None:
    if source is None:
        return {}
    try:
        return tomllib.loads(source)
    except tomllib.TOMLDecodeError:
        return None


def is_workspace_package_dependency(name: str, specification: Any, workspace_names: set[str]) -> bool:
    if name in workspace_names:
        return True
    return isinstance(specification, dict) and specification.get("package") in workspace_names


def external_dependencies(table: Any, workspace_names: set[str]) -> Any:
    if not isinstance(table, dict):
        return table
    return {
        name: specification
        for name, specification in table.items()
        if not is_workspace_package_dependency(name, specification, workspace_names)
    }


def dependency_sections(value: dict[str, Any], workspace_names: set[str]) -> dict[str, Any]:
    result = {
        key: external_dependencies(value[key], workspace_names)
        for key in DEPENDENCY_TABLES
        if key in value
    }
    workspace = value.get("workspace")
    if isinstance(workspace, dict) and "dependencies" in workspace:
        result["workspace.dependencies"] = external_dependencies(workspace["dependencies"], workspace_names)
    target = value.get("target")
    if isinstance(target, dict):
        for name, table in target.items():
            if not isinstance(table, dict):
                continue
            for key in DEPENDENCY_TABLES:
                if key in table:
                    result[f"target.{name}.{key}"] = external_dependencies(table[key], workspace_names)
    return result


def manifest_has_external_dependency_change(before: str | None, after: str | None, workspace_names: set[str]) -> bool:
    before_toml = toml(before)
    after_toml = toml(after)
    if before_toml is None or after_toml is None:
        return True
    return dependency_sections(before_toml, workspace_names) != dependency_sections(after_toml, workspace_names)


def workspace_package_names(before: str | None, after: str | None) -> set[str]:
    names: set[str] = set()
    for source in (before, after):
        parsed = toml(source)
        package = parsed.get("package") if parsed is not None else None
        if isinstance(package, dict) and isinstance(package.get("name"), str):
            names.add(package["name"])
    for manifest in git_text("ls-files", "*Cargo.toml").splitlines():
        try:
            package = tomllib.loads(Path(manifest).read_text(encoding="utf-8")).get("package")
        except (OSError, tomllib.TOMLDecodeError):
            continue
        if isinstance(package, dict) and isinstance(package.get("name"), str):
            names.add(package["name"])
    return names


def lock_external_packages(source: str | None, workspace_names: set[str]) -> set[tuple[str, str, str]]:
    parsed = toml(source)
    if parsed is None:
        return {("__unparseable__", "", "")}
    entries = parsed.get("package", [])
    if not isinstance(entries, list):
        return {("__unparseable__", "", "")}
    packages: set[tuple[str, str, str]] = set()
    for entry in entries:
        if not isinstance(entry, dict):
            return {("__unparseable__", "", "")}
        name = entry.get("name")
        if not isinstance(name, str) or name in workspace_names:
            continue
        packages.add((name, str(entry.get("version", "")), str(entry.get("source", ""))))
    return packages


def lock_has_external_dependency_change(before: str | None, after: str | None, names: set[str]) -> bool:
    if toml(before) is None or toml(after) is None:
        return True
    return lock_external_packages(before, names) != lock_external_packages(after, names)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--staged", action="store_true")
    parser.add_argument("--base")
    parser.add_argument("--head")
    args = parser.parse_args()
    if not args.staged and not args.head:
        parser.error("--head is required unless --staged is used")

    for path in changed_paths(args.base, args.head, args.staged):
        if path in {"docs/dependency-policy.md"} or path.startswith("docs/release/") and path.endswith(".md"):
            return 0
        if not (path == "Cargo.toml" or path == "Cargo.lock" or path.endswith("/Cargo.toml") or path.endswith("/Cargo.lock")):
            continue
        before = object_at(args.base, path, False) if not args.staged else object_at("HEAD", path, False)
        after = object_at(args.head, path, args.staged)
        names = workspace_package_names(before, after)
        if path.endswith("Cargo.toml") and manifest_has_external_dependency_change(before, after, names):
            return 0
        if path.endswith("Cargo.lock"):
            if lock_has_external_dependency_change(before, after, names):
                return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
