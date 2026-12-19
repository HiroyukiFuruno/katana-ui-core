from __future__ import annotations
import time
from pathlib import Path
from typing import Any
from .window_names import activate_storybook_window, input_cmd, screen_point, set_clipboard


def operate_matrix_check(
    root: Path,
    helper: Path,
    page: str,
    check: str,
    bounds: tuple[int, int, int, int],
    row: dict[str, Any],
) -> None:
    def pt(x: int, y: int) -> tuple[int, int]:
        return screen_point(bounds, row, x, y)

    if page == "text" and check == "text_drag_selection":
        input_cmd(root, helper, "drag", *pt(438, 254), *pt(522, 254), 12)
        return
    if page == "text" and check == "text_keyboard_copy":
        input_cmd(root, helper, "drag", *pt(438, 254), *pt(522, 254), 24)
        time.sleep(0.4)
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "cmdkey", "c")
        time.sleep(0.25)
        return
    if page == "text" and check == "text_keyboard_paste":
        set_clipboard(root, "native paste")
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "cmdkey", "v")
        return
    if page == "text" and check == "text_zero_distance_drag_no_selection":
        input_cmd(root, helper, "drag", *pt(438, 254), *pt(438, 254), 1)
        return
    if page == "checkbox" and check == "checkbox_pointer_checks_both_rows":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        input_cmd(root, helper, "click", *pt(484, 320), 160000)
        return
    if page == "checkbox" and check == "row_click":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        return
    if page == "checkbox" and check == "checkbox_keyboard_toggle":
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "key", "tab")
        time.sleep(0.35)
        input_cmd(root, helper, "key", "space")
        time.sleep(0.25)
        return
    if page == "checkbox" and check == "checkbox_keyboard_toggle_off":
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "key", "tab")
        time.sleep(0.35)
        input_cmd(root, helper, "key", "space")
        time.sleep(0.35)
        input_cmd(root, helper, "key", "space")
        time.sleep(0.25)
        return
    if page == "checkbox" and check == "checkbox_keyboard_focused_secondary_row":
        input_cmd(root, helper, "click", *pt(484, 320), 160000)
        input_cmd(root, helper, "key", "space")
        return
    if page == "checkbox" and check == "checkbox_focus":
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "key", "tab")
        return
    if page == "checkbox" and check == "checkbox_hover_no_click_event":
        input_cmd(root, helper, "move", *pt(484, 276))
        return
    if page == "checkbox" and check == "checkbox_hover_secondary_row":
        input_cmd(root, helper, "move", *pt(484, 320))
        return
    if page == "checkbox" and check == "disabled_focus_keyboard_block":
        activate_storybook_window(root)
        time.sleep(0.15)
        input_cmd(root, helper, "key", "tab")
        time.sleep(0.25)
        input_cmd(root, helper, "key", "space")
        time.sleep(0.15)
        input_cmd(root, helper, "key", "space")
        return
    if page == "checkbox" and check == "checkbox_disabled_pointer_block":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        return
    if page == "progress-bar" and check == "progress_preview_click":
        input_cmd(root, helper, "click", *pt(484, 276), 160000)
        return
    if page == "progress-bar" and check == "progress_timed_tick":
        time.sleep(0.35)
        return
    if page == "progress-bar" and check == "progress_timed_cycle":
        time.sleep(0.85)
        return
    if page == "progress-bar" and check == "progress_indeterminate_segment_motion":
        time.sleep(0.6)
        return
    if page == "tooltip" and check == "tooltip_idle_bubble_hidden_until_hover":
        time.sleep(0.35)
        return
    if page == "tooltip" and check == "tooltip_anchor_hover_open":
        input_cmd(root, helper, "move", *pt(482, 298))
        time.sleep(0.35)
        return
    if page == "tooltip" and check == "tooltip_hover_idempotent":
        input_cmd(root, helper, "move", *pt(482, 298))
        time.sleep(0.2)
        input_cmd(root, helper, "move", *pt(482, 298))
        time.sleep(0.2)
        return
    if page == "tooltip" and check == "tooltip_hover_leave_close":
        input_cmd(root, helper, "move", *pt(482, 298))
        time.sleep(0.35)
        input_cmd(root, helper, "move", *pt(348, 226))
        return
    if page == "tooltip" and check == "tooltip_focus_open":
        input_cmd(root, helper, "key", "tab")
        return
    if page == "modal" and check == "modal_keyboard_escape":
        input_cmd(root, helper, "key", "tab")
        input_cmd(root, helper, "key", "escape")
        return
    if page == "modal" and check == "modal_escape_removes_surface":
        input_cmd(root, helper, "key", "tab")
        input_cmd(root, helper, "key", "escape")
        return
    if page == "modal" and check == "modal_escape_after_close_idempotent":
        input_cmd(root, helper, "key", "tab")
        input_cmd(root, helper, "key", "escape")
        input_cmd(root, helper, "key", "escape")
        return
    if page == "modal" and check == "modal_focus_trap":
        input_cmd(root, helper, "key", "tab")
        return
    if page == "tree-view" and check == "preview_click":
        input_cmd(root, helper, "click", *pt(402, 260), 180000)
        return
    if page == "tree-view" and check == "tree_keyboard_select":
        input_cmd(root, helper, "key", "tab")
        time.sleep(0.35)
        input_cmd(root, helper, "key", "enter")
        return
    if page == "tree-view" and check == "tree_focus_item":
        input_cmd(root, helper, "key", "tab")
        return
    if page == "tree-view" and check == "tree_hover_item":
        input_cmd(root, helper, "move", *pt(402, 260))
        return
    if page == "tree-view" and check == "tree_view_context_menu":
        input_cmd(root, helper, "rightclick", *pt(348, 226))
        return
    if page == "tree-view" and check == "tree_scroll_retained":
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        input_cmd(root, helper, "scroll", *pt(359, 253), -8)
        time.sleep(0.2)
        input_cmd(root, helper, "click", *pt(402, 260), 180000)
        return
    if page == "color-picker-rgba" and check == "color_picker_alpha_drag":
        input_cmd(root, helper, "drag", *pt(438, 254), *pt(522, 254), 12)
        return
    raise RuntimeError(f"unsupported matrix scenario {page}:{check}")
