from __future__ import annotations
import argparse
import json
import os
import re
import sys
from pathlib import Path
from .context import ALLOWED_PACKAGES


class RunnerError(RuntimeError):
    pass


def fail(message: str) -> None:
    print(message, file=sys.stderr)
    raise RunnerError(message)


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser()
    p.add_argument("--artifact-json")
    p.add_argument("--metadata-json")
    p.add_argument("--logs-dir")
    p.add_argument("--max-parallel-binaries", type=int)
    p.add_argument("--test-threads", type=int)
    p.add_argument("--self-test", action="store_true")
    return p.parse_args()


def ensure_llvm_profile_file(env: dict[str, str]) -> None:
    value = env.get("LLVM_PROFILE_FILE", "")
    if not value:
        fail("LLVM_PROFILE_FILE is required")
    if "%p" not in value:
        fail("LLVM_PROFILE_FILE must include %p placeholder")
    if not re.search(r"%\d*m", value):
        fail("LLVM_PROFILE_FILE must include %m-like placeholder")


def read_json(path: str) -> object:
    try:
        return json.loads(Path(path).read_text())
    except (OSError, json.JSONDecodeError) as error:
        fail(f"failed to read JSON '{path}': {error}")


def parse_metadata(path: str) -> dict[str, tuple[str, Path]]:
    data = read_json(path)
    if not isinstance(data, dict):
        fail("metadata JSON is not an object")
    packages = data.get("packages")
    if not isinstance(packages, list):
        fail("metadata JSON missing packages list")
    md_dir = Path(path).resolve().parent
    allowed: dict[str, tuple[str, Path]] = {}
    found: set[str] = set()
    for raw in packages:
        if not isinstance(raw, dict):
            fail("metadata package is not an object")
        name = raw.get("name")
        pid = raw.get("id")
        manifest_raw = raw.get("manifest_path")
        if name not in ALLOWED_PACKAGES:
            continue
        if not isinstance(name, str) or not isinstance(pid, str) or not isinstance(manifest_raw, str) or pid in allowed:
            fail("metadata package missing required field")
        if name in found:
            fail(f"duplicate package name '{name}'")
        manifest = Path(manifest_raw)
        if not manifest.is_absolute():
            manifest = (md_dir / manifest).resolve()
        if not manifest.exists():
            fail(f"manifest not found: {manifest}")
        allowed[pid] = (name, manifest.parent)
        found.add(name)
    if len(found) != len(ALLOWED_PACKAGES):
        missing = [n for n in ALLOWED_PACKAGES if n not in found]
        fail(f"metadata missing required packages: {', '.join(missing)}")
    return allowed


def parse_artifacts(path: str, allowed: dict[str, tuple[str, Path]]) -> list[tuple[str, Path, Path]]:
    try:
        lines = Path(path).read_text().splitlines()
    except OSError as error:
        fail(f"failed to read artifact stream '{path}': {error}")
    seen: set[Path] = set()
    counts = {name: 0 for name in ALLOWED_PACKAGES}
    bins: list[tuple[str, Path, Path]] = []
    for line_no, raw in enumerate(lines, 1):
        if not raw.strip():
            continue
        try:
            e = json.loads(raw)
        except json.JSONDecodeError as error:
            fail(f"artifact JSON invalid at line {line_no}: {error}")
        if not isinstance(e, dict) or e.get("reason") != "compiler-artifact":
            continue
        profile = e.get("profile")
        is_test_executable = isinstance(profile, dict) and profile.get("test") is True
        repair_bind_executable = os.environ.get("KUC_COVERAGE_BIND_TARGET") == "1"
        if not is_test_executable and not repair_bind_executable:
            continue
        pid = e.get("package_id")
        exe_raw = e.get("executable")
        if not isinstance(pid, str) or pid not in allowed:
            if not is_test_executable:
                continue
            fail(f"artifact line {line_no}: unknown package_id '{pid}'")
        if not isinstance(exe_raw, str) or not exe_raw:
            if not is_test_executable:
                continue
            fail(f"artifact line {line_no}: missing executable")
        name, manifest_dir = allowed[pid]
        exe = Path(exe_raw)
        if not exe.is_absolute():
            exe = manifest_dir / exe
        exe = exe.resolve()
        if not exe.exists():
            fail(f"artifact line {line_no}: executable not found '{exe}'")
        if not os.access(exe, os.X_OK):
            if os.environ.get("KUC_COVERAGE_BIND_TARGET") == "1":
                try:
                    exe.chmod(exe.stat().st_mode | 0o111)
                except OSError as error:
                    fail(f"artifact line {line_no}: failed to restore executable mode '{exe}': {error}")
            if not os.access(exe, os.X_OK):
                fail(f"artifact line {line_no}: executable not runnable '{exe}'")
        if not is_test_executable:
            continue
        if exe in seen:
            fail(f"artifact line {line_no}: duplicate executable '{exe}'")
        seen.add(exe)
        counts[name] += 1
        bins.append((name, exe, manifest_dir))
    if not bins:
        fail("no test executables discovered from artifact stream")
    missing = [name for name in ALLOWED_PACKAGES if counts[name] == 0]
    if missing:
        fail(f"no test executable discovered for package(s): {', '.join(missing)}")
    return bins
