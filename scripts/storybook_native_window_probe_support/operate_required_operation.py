from __future__ import annotations
import time
from pathlib import Path
from typing import Any
from .parse_modal_summary import operate
from .window_names import input_cmd, screen_point


def operate_required_operation(
    root: Path,
    helper: Path,
    page: str,
    operation: str,
    bounds: tuple[int, int, int, int],
    row: dict[str, Any],
) -> None:
    def pt(x: int, y: int) -> tuple[int, int]:
        return screen_point(bounds, row, x, y)

    if operation == "pointer":
        operate(root, helper, page, bounds, row)
        return
    if operation == "hover":
        if page == "tooltip":
            input_cmd(root, helper, "move", *pt(482, 298))
        elif page in {"checkbox", "radio"}:
            input_cmd(root, helper, "move", *pt(484, 276))
        elif page == "tree-view":
            input_cmd(root, helper, "move", *pt(402, 260))
        elif page == "breadcrumb":
            input_cmd(root, helper, "move", *pt(594, 278))
        elif page == "status-bar":
            input_cmd(root, helper, "move", *pt(390, 292))
        else:
            input_cmd(root, helper, "move", *pt(345, 223))
        time.sleep(0.25)
        return
    if operation == "focus":
        if page in {"text-input", "text-area"}:
            input_cmd(root, helper, "click", *pt(410, 276), 120000)
            return
        input_cmd(root, helper, "key", "tab")
        return
    if operation == "keyboard":
        if page in {"closeable-tab-strip", "tabs"}:
            input_cmd(root, helper, "cmdkey", "2")
            return
        if page in {"text-input", "text-area"}:
            input_cmd(root, helper, "click", *pt(410, 276), 120000)
            input_cmd(root, helper, "key", "a")
            input_cmd(root, helper, "key", "b")
            return
        if page == "search-box":
            input_cmd(root, helper, "key", "tab")
            input_cmd(root, helper, "key", "a")
            input_cmd(root, helper, "key", "enter")
            return
        input_cmd(root, helper, "key", "tab")
        time.sleep(0.18)
        input_cmd(root, helper, "key", "space")
        time.sleep(0.18)
        input_cmd(root, helper, "key", "enter")
        return
    if operation == "scroll":
        if page in {"closeable-tab-strip", "tabs"}:
            input_cmd(root, helper, "hscroll", *pt(430, 280), -8)
            return
        if page == "drag-and-drop":
            input_cmd(root, helper, "click", *pt(388, 327), 120000)
            return
        if page == "scroll-area":
            input_cmd(root, helper, "scroll", *pt(380, 280), -8)
            input_cmd(root, helper, "scroll", *pt(380, 280), -8)
            return
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        return
    if operation == "drag":
        if page in {"closeable-tab-strip", "tabs"}:
            input_cmd(root, helper, "drag", *pt(390, 280), *pt(500, 280), 14)
            return
        if page == "drag-and-drop":
            input_cmd(root, helper, "drag", *pt(461, 279), *pt(739, 291), 14)
            return
        if page == "scroll-area":
            input_cmd(root, helper, "drag", *pt(624, 271), *pt(624, 315), 12)
            return
        if page == "split-pane":
            input_cmd(root, helper, "drag", *pt(455, 259), *pt(500, 259), 12)
            return
        input_cmd(root, helper, "drag", *pt(360, 258), *pt(540, 258), 14)
        return
    if operation == "resize":
        if page == "drag-and-drop":
            input_cmd(root, helper, "click", *pt(806, 301), 120000)
            return
        if page == "panel":
            input_cmd(root, helper, "drag", *pt(1014, 560), *pt(1038, 584), 12)
            return
        if page == "scroll-area":
            input_cmd(root, helper, "drag", *pt(626, 318), *pt(650, 342), 12)
            return
        if page == "split-pane":
            input_cmd(root, helper, "drag", *pt(603, 303), *pt(630, 330), 12)
            return
        input_cmd(root, helper, "drag", *pt(681, 348), *pt(720, 382), 12)
        return
    if operation == "context_menu":
        if page in {"closeable-tab-strip", "tabs"}:
            input_cmd(root, helper, "rightclick", *pt(390, 280))
            return
        if page == "menu":
            input_cmd(root, helper, "click", *pt(382, 260), 120000)
            input_cmd(root, helper, "rightclick", *pt(692, 226))
            return
        if page == "menu-button":
            input_cmd(root, helper, "rightclick", *pt(392, 268))
            return
        input_cmd(root, helper, "rightclick", *pt(348, 226))
        return
    if operation == "timed_tick":
        time.sleep(0.8)
        return
    raise RuntimeError(f"unsupported required operation {page}:{operation}")


def state_rows(rows: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [
        row
        for row in rows
        if row.get("action_count", 0) > 0
        or row.get("settings_revision", 0) > 0
        or row.get("last_action") != "none"
        or row.get("last_event") != "none"
    ]
