from __future__ import annotations
import json
import subprocess
import time
from pathlib import Path
from typing import Any
from .parse_args import parse_bounds, run, window_bounds
from .titlebar_fallback import MAIN_WINDOW_TITLE, MODAL_WINDOW_TITLE, PROCESS_NAME, TITLEBAR_FALLBACK


def window_names(root: Path) -> list[str]:
    script = (
        f'tell application "System Events" to tell process "{PROCESS_NAME}" '
        "to get name of windows"
    )
    result = run(root, ["osascript", "-e", script], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode != 0:
        return []
    return [part.strip() for part in result.stdout.replace("\n", "").split(",") if part.strip()]


def named_window_bounds(root: Path, title: str) -> tuple[int, int, int, int] | None:
    script = f'''
tell application "System Events"
    tell process "{PROCESS_NAME}"
        repeat with currentWindow in windows
            if name of currentWindow is "{title}" then
                set windowPosition to position of currentWindow
                set windowSize to size of currentWindow
                return (item 1 of windowPosition as text) & "," & (item 2 of windowPosition as text) & "," & (item 1 of windowSize as text) & "," & (item 2 of windowSize as text)
            end if
        end repeat
    end tell
end tell
'''
    result = run(root, ["osascript", "-e", script], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return parse_bounds(result.stdout) if result.returncode == 0 else None


def wait_for_modal_window(root: Path, timeout: float = 12.0) -> dict[str, Any] | None:
    deadline = time.time() + timeout
    while time.time() < deadline:
        names = window_names(root)
        modal_bounds = named_window_bounds(root, MODAL_WINDOW_TITLE)
        if MAIN_WINDOW_TITLE in names and MODAL_WINDOW_TITLE in names and modal_bounds:
            return {
                "names": names,
                "front_window_name": names[0] if names else None,
                "modal_bounds": modal_bounds,
            }
        time.sleep(0.1)
    names = window_names(root)
    modal_bounds = named_window_bounds(root, MODAL_WINDOW_TITLE)
    if not names and not modal_bounds:
        return None
    return {
        "names": names,
        "front_window_name": names[0] if names else None,
        "modal_bounds": modal_bounds,
    }


def read_rows(trace_path: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    if not trace_path.exists():
        return rows
    for line in trace_path.read_text().splitlines():
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(value, dict):
            rows.append(value)
    return rows


def wait_for_window(
    root: Path,
    trace_path: Path,
    timeout: float = 12.0,
) -> tuple[tuple[int, int, int, int] | None, dict[str, Any] | None]:
    deadline = time.time() + timeout
    bounds = None
    rows: list[dict[str, Any]] = []
    while time.time() < deadline:
        bounds = window_bounds(root)
        rows = read_rows(trace_path)
        if bounds and rows:
            return bounds, rows[-1]
        time.sleep(0.1)
    return bounds, rows[-1] if rows else None


def activate_storybook_window(root: Path) -> None:
    script = f'''
tell application "System Events"
    if exists process "{PROCESS_NAME}" then
        set frontmost of process "{PROCESS_NAME}" to true
    end if
end tell
'''
    run(root, ["osascript", "-e", script], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    time.sleep(0.2)


def screen_point(
    bounds: tuple[int, int, int, int],
    row: dict[str, Any],
    canvas_x: int,
    canvas_y: int,
) -> tuple[int, int]:
    left, top, _width, height = bounds
    canvas_height = int(row.get("height") or 920)
    chrome_height = max(0, height - canvas_height) or TITLEBAR_FALLBACK
    return (left + canvas_x, top + chrome_height + canvas_y)


def input_cmd(root: Path, helper: Path, mode: str, *args: object) -> None:
    result = run(
        root,
        [str(helper), mode, *[str(arg) for arg in args]],
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stdout)


def set_clipboard(root: Path, text: str) -> None:
    result = run(
        root,
        ["pbcopy"],
        input=text,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    if result.returncode != 0:
        raise RuntimeError(result.stdout)


def click_modal_center(root: Path, helper: Path, modal_bounds: tuple[int, int, int, int]) -> None:
    left, top, width, height = modal_bounds
    input_cmd(root, helper, "click", left + width // 2, top + height // 2, 80000)


def click_modal_and_escape(root: Path, helper: Path, modal_bounds: tuple[int, int, int, int]) -> None:
    click_modal_center(root, helper, modal_bounds)
    input_cmd(root, helper, "key", "escape")
