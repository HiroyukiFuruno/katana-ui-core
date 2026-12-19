from guardrails.rust_source import read_module
from pathlib import Path
from .root import ROOT
from .storybook_manifest_required_arrays import (
    STORYBOOK_MANIFEST_OPERATION_KINDS,
    STORYBOOK_MANIFEST_REQUIRED_ARRAYS,
    STORYBOOK_MANIFEST_REQUIRED_TEST_KEYS,
)


def missing_tokens(path: Path, tokens: tuple[str, ...]) -> list[str]:
    source = read_module(path)
    return [f"{path.relative_to(ROOT)}: missing `{token}`" for token in tokens if token not in source]


def path_label(path: Path, root: Path = ROOT) -> str:
    try:
        return path.relative_to(root).as_posix()
    except ValueError:
        return path.as_posix()


def storybook_effective_value(
    manifest: dict,
    entry: dict,
    key: str,
) -> object:
    value = entry.get(key)
    if value:
        return value
    engine = entry.get("engine")
    defaults = manifest.get("defaults_by_engine", {})
    if not isinstance(defaults, dict) or not isinstance(engine, str):
        return value
    engine_defaults = defaults.get(engine, {})
    if not isinstance(engine_defaults, dict):
        return value
    return engine_defaults.get(key, value)


def storybook_effective_list_failures(
    manifest_path: Path,
    root: Path,
    manifest: dict,
    entry: dict,
    page: str,
) -> list[str]:
    failures: list[str] = []
    for key in STORYBOOK_MANIFEST_REQUIRED_ARRAYS:
        value = storybook_effective_value(manifest, entry, key)
        if not isinstance(value, list) or not value:
            failures.append(
                f"{path_label(manifest_path, root)}: Storybook page `{page}` "
                f"must have effective `{key}`"
            )
    operations = storybook_effective_value(manifest, entry, "required_operations")
    if isinstance(operations, list):
        declared = set(manifest.get("operation_kinds", STORYBOOK_MANIFEST_OPERATION_KINDS))
        unknown = sorted(str(operation) for operation in operations if operation not in declared)
        if unknown:
            failures.append(
                f"{path_label(manifest_path, root)}: Storybook page `{page}` "
                f"has unknown required operation(s): {', '.join(unknown)}"
            )
    return failures


def storybook_effective_test_failures(
    manifest_path: Path,
    root: Path,
    manifest: dict,
    entry: dict,
    page: str,
) -> list[str]:
    tests = storybook_effective_value(manifest, entry, "tests")
    if not isinstance(tests, dict):
        return [
            f"{path_label(manifest_path, root)}: Storybook page `{page}` "
            "must have effective `tests`"
        ]
    failures: list[str] = []
    for key in STORYBOOK_MANIFEST_REQUIRED_TEST_KEYS:
        value = tests.get(key)
        if not isinstance(value, list) or not value:
            failures.append(
                f"{path_label(manifest_path, root)}: Storybook page `{page}` "
                f"must have effective `tests.{key}`"
            )
    return failures
