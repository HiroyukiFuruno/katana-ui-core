from __future__ import annotations
import time
from pathlib import Path
from typing import Any
from .titlebar_fallback import MAIN_WINDOW_TITLE, MODAL_WINDOW_TITLE
from .window_names import input_cmd, screen_point


def parse_modal_summary(output: str) -> dict[str, Any]:
    prefix = "katana-ui-core-storybook-modal-window:"
    flags: dict[str, Any] = {}
    for line in output.splitlines():
        if not line.startswith(prefix):
            continue
        for token in line.removeprefix(prefix).strip().split():
            if "=" not in token:
                continue
            key, value = token.split("=", 1)
            if value == "true":
                flags[key] = True
            elif value == "false":
                flags[key] = False
            else:
                try:
                    flags[key] = int(value)
                except ValueError:
                    flags[key] = value
    return flags


def modal_window_contract_failures(
    check: str,
    window_info: dict[str, Any],
    summary: dict[str, Any],
    exited_after_escape: bool,
    front_window_after_tab: str | None = None,
) -> list[str]:
    failures: list[str] = []
    names = window_info.get("names") or []
    if MAIN_WINDOW_TITLE not in names or MODAL_WINDOW_TITLE not in names:
        failures.append("expected separate Storybook and Modal windows")
    if window_info.get("front_window_name") != MODAL_WINDOW_TITLE:
        failures.append("expected modal window to be the front window")
    for key in [
        "modal_window_opened",
        "same_display",
        "frontmost",
        "state_reflected",
        "overlay_rendered",
    ]:
        if summary.get(key) is not True:
            failures.append(f"expected modal summary {key}=true")
    if check in {
        "modal_keyboard_escape",
        "modal_escape_removes_surface",
        "modal_escape_after_close_idempotent",
    } and not exited_after_escape:
        failures.append("expected Escape in modal window to close the modal run")
    if check == "modal_focus_trap" and front_window_after_tab != MODAL_WINDOW_TITLE:
        failures.append("expected Tab to keep modal window frontmost")
    return failures


def operate(
    root: Path,
    helper: Path,
    page: str,
    bounds: tuple[int, int, int, int],
    row: dict[str, Any],
) -> None:
    def pt(x: int, y: int) -> tuple[int, int]:
        return screen_point(bounds, row, x, y)

    if page == "tooltip":
        input_cmd(root, helper, "move", *pt(482, 298))
        time.sleep(0.35)
        return
    if page == "progress-bar":
        time.sleep(1.2)
        return
    if page == "menu":
        input_cmd(root, helper, "click", *pt(381, 261), 160000)
        return
    if page == "tree-view":
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        time.sleep(0.2)
        input_cmd(root, helper, "click", *pt(402, 260), 180000)
        return
    if page == "checkbox":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        input_cmd(root, helper, "click", *pt(484, 320), 160000)
        return
    if page == "radio":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        return
    if page == "toggle":
        input_cmd(root, helper, "click", *pt(632, 275), 160000)
        input_cmd(root, helper, "click", *pt(632, 275), 160000)
        return
    if page == "text":
        input_cmd(root, helper, "click", *pt(345, 223), 160000)
        return
    if page in {"button", "text-button"}:
        input_cmd(root, helper, "click", *pt(361, 273), 160000)
        return
    if page == "svg-button":
        input_cmd(root, helper, "click", *pt(367, 273), 160000)
        return
    if page == "icon-text-button":
        input_cmd(root, helper, "click", *pt(365, 273), 160000)
        return
    input_cmd(root, helper, "click", *pt(345, 223), 160000)
