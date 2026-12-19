from __future__ import annotations
import argparse
import json
import os
import platform
import shlex
import subprocess
from pathlib import Path
from typing import Any
from .c_source import C_SOURCE
from .titlebar_fallback import (
    DEFAULT_AUDIT,
    DEFAULT_BINARY,
    DEFAULT_FRAMES,
    DEFAULT_HELPER_DIR,
    DEFAULT_MANIFEST,
    DEFAULT_TRACE_DIR,
    PROCESS_NAME,
)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Drive the visible KUC Storybook window with native macOS input.",
    )
    parser.add_argument("pages", nargs="*", help="Optional Storybook page ids to probe.")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--manifest", type=Path, default=DEFAULT_MANIFEST)
    parser.add_argument("--audit", type=Path, default=DEFAULT_AUDIT)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_TRACE_DIR)
    parser.add_argument("--helper-dir", type=Path, default=DEFAULT_HELPER_DIR)
    parser.add_argument("--binary", type=Path, default=DEFAULT_BINARY)
    parser.add_argument("--frames", default=DEFAULT_FRAMES)
    parser.add_argument("--skip-build", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--matrix",
        action="store_true",
        help="Run per-acceptance-check native scenarios for unresolved Storybook UI.",
    )
    parser.add_argument(
        "--full-sweep",
        action="store_true",
        help="Run every manifest required operation through a native Storybook window.",
    )
    return parser.parse_args()


def resolve(root: Path, path: Path) -> Path:
    return path if path.is_absolute() else root / path


def run(root: Path, cmd: list[str], **kwargs: Any) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=root, text=True, **kwargs)


def require_macos() -> None:
    if platform.system() != "Darwin":
        raise SystemExit("storybook native window probe requires macOS native input APIs")


def ensure_helper(root: Path, helper_dir: Path) -> Path:
    helper_dir.mkdir(parents=True, exist_ok=True)
    helper = helper_dir / "kuc_native_input"
    source = helper.with_suffix(".c")
    current_source = source.read_text() if source.exists() else None
    if current_source != C_SOURCE:
        source.write_text(C_SOURCE)
    if helper.exists() and current_source == C_SOURCE:
        return helper
    result = run(
        root,
        [
            "clang",
            "-Wno-deprecated-declarations",
            "-framework",
            "ApplicationServices",
            str(source),
            "-o",
            str(helper),
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    if result.returncode != 0:
        print(result.stdout)
        raise SystemExit(result.returncode)
    return helper


def cargo_command() -> list[str]:
    cargo = os.environ.get("CARGO", "cargo")
    return shlex.split(cargo)


def ensure_binary(root: Path, binary: Path, skip_build: bool) -> None:
    if skip_build:
        return
    result = run(
        root,
        [
            *cargo_command(),
            "build",
            "--release",
            "-p",
            "katana-ui-core-storybook",
            "--locked",
        ],
    )
    if result.returncode != 0:
        raise SystemExit(result.returncode)


def manifest_entries(data: dict[str, Any]) -> list[dict[str, Any]]:
    entries = data.get("ui", [])
    if not isinstance(entries, list):
        raise SystemExit("manifest `ui` must be an array")
    for entry in entries:
        if not isinstance(entry, dict) or not isinstance(entry.get("page"), str):
            raise SystemExit("manifest ui entries must contain page strings")
    return entries


def manifest_pages(manifest_path: Path) -> list[str]:
    data = json.loads(manifest_path.read_text())
    return [entry["page"] for entry in manifest_entries(data)]


def required_operations_for_manifest_entry(
    manifest: dict[str, Any],
    entry: dict[str, Any],
) -> list[str]:
    explicit = entry.get("required_operations")
    if isinstance(explicit, list) and explicit:
        return [str(item) for item in explicit]
    engine = entry.get("engine")
    defaults = manifest.get("defaults_by_engine", {}).get(engine, {})
    operations = defaults.get("required_operations", [])
    return [str(item) for item in operations]


def parse_bounds(output: str) -> tuple[int, int, int, int] | None:
    parts = [part.strip() for part in output.replace("\n", "").split(",")]
    try:
        nums = [int(part) for part in parts if part]
    except ValueError:
        return None
    if len(nums) != 4:
        return None
    return (nums[0], nums[1], nums[2], nums[3])


def window_bounds(root: Path) -> tuple[int, int, int, int] | None:
    script = (
        f'tell application "System Events" to tell process "{PROCESS_NAME}" '
        "to get {position, size} of window 1"
    )
    result = run(root, ["osascript", "-e", script], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return parse_bounds(result.stdout) if result.returncode == 0 else None
