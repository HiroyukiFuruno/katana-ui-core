from __future__ import annotations
from .titlebar_fallback import EXPECTED_TRACE_CONTRACTS


FULL_SWEEP_MATRIX_CHECKS: dict[tuple[str, str], list[str]] = {
    ("text", "drag"): ["text_drag_selection"],
    ("text", "keyboard"): ["text_keyboard_copy", "text_keyboard_paste"],
    ("checkbox", "pointer"): ["row_click", "checkbox_pointer_checks_both_rows"],
    ("checkbox", "keyboard"): ["checkbox_keyboard_toggle", "checkbox_keyboard_toggle_off"],
    ("checkbox", "focus"): ["checkbox_focus"],
    ("checkbox", "hover"): ["checkbox_hover_no_click_event", "checkbox_hover_secondary_row"],
    ("progress-bar", "pointer"): ["progress_preview_click"],
    ("progress-bar", "timed_tick"): [
        "progress_timed_tick",
        "progress_timed_cycle",
        "progress_indeterminate_segment_motion",
    ],
    ("tooltip", "hover"): [
        "tooltip_anchor_hover_open",
        "tooltip_hover_idempotent",
        "tooltip_hover_leave_close",
    ],
    ("tooltip", "focus"): ["tooltip_focus_open"],
    ("modal", "pointer"): ["modal_escape_removes_surface"],
    ("modal", "keyboard"): ["modal_keyboard_escape", "modal_escape_after_close_idempotent"],
    ("modal", "focus"): ["modal_focus_trap"],
    ("tree-view", "pointer"): ["preview_click"],
    ("tree-view", "keyboard"): ["tree_keyboard_select"],
    ("tree-view", "focus"): ["tree_focus_item"],
    ("tree-view", "hover"): ["tree_hover_item"],
    ("tree-view", "scroll"): ["tree_scroll_retained"],
    ("tree-view", "context_menu"): ["tree_view_context_menu"],
    ("color-picker-rgba", "drag"): ["color_picker_alpha_drag"],
}
INPUT_CONTRACTS: dict[tuple[str, str], list[dict[str, object]]] = {
    ("text", "text_drag_selection"): EXPECTED_TRACE_CONTRACTS["text"],
    ("text", "text_keyboard_copy"): [
        {
            "last_action": "copy_selection",
            "last_event": "clipboard_copy",
            "state_label": "clipboard=selected_text",
            "clipboard_text_len__min": 1,
        }
    ],
    ("checkbox", "checkbox_pointer_checks_both_rows"): EXPECTED_TRACE_CONTRACTS["checkbox"],
    ("checkbox", "row_click"): [
        {
            "last_action": "checkbox_toggle",
            "last_event": "checked_changed",
            "state_label": "before=false after=true",
            "checkbox_0_checked": True,
            "checkbox_focused_index": 0,
        }
    ],
    ("checkbox", "checkbox_keyboard_toggle"): [
        {
            "last_action": "checkbox_keyboard_toggle",
            "last_event": "checked_changed",
            "state_label": "before=false after=true",
            "checkbox_0_checked": True,
            "checkbox_focused_index": 0,
        }
    ],
    ("checkbox", "checkbox_keyboard_toggle_off"): [
        {
            "last_action": "checkbox_keyboard_toggle",
            "last_event": "checked_changed",
            "state_label": "before=true after=false",
            "checkbox_0_checked": False,
            "checkbox_focused_index": 0,
        }
    ],
    ("checkbox", "checkbox_keyboard_focused_secondary_row"): [
        {
            "last_action": "checkbox_keyboard_toggle",
            "last_event": "checked_changed",
            "state_label": "before=true after=false",
            "checkbox_0_checked": False,
            "checkbox_1_checked": False,
            "checkbox_focused_index": 1,
        }
    ],
    ("checkbox", "checkbox_focus"): [
        {
            "last_action": "checkbox_focus",
            "last_event": "checkbox_focused",
            "state_label": "focused=true",
            "checkbox_focused_index": 0,
        }
    ],
    ("checkbox", "checkbox_hover_no_click_event"): [
        {
            "last_action": "none",
            "last_event": "none",
            "action_count": 0,
            "checkbox_0_checked": False,
            "checkbox_hovered_index": 0,
        }
    ],
    ("checkbox", "checkbox_hover_secondary_row"): [
        {
            "last_action": "none",
            "last_event": "none",
            "action_count": 0,
            "checkbox_0_checked": False,
            "checkbox_1_checked": False,
            "checkbox_hovered_index": 1,
        }
    ],
    ("checkbox", "disabled_focus_keyboard_block"): [
        {
            "preset_index": 2,
            "last_action": "checkbox_keyboard_blocked",
            "last_event": "checkbox_keyboard_ignored",
            "state_label": "disabled=true",
            "checkbox_0_checked": False,
            "checkbox_1_checked": False,
        }
    ],
    ("checkbox", "checkbox_disabled_pointer_block"): [
        {
            "preset_index": 2,
            "last_action": "none",
            "last_event": "none",
            "action_count": 0,
            "checkbox_0_checked": False,
            "checkbox_1_checked": False,
        }
    ],
    ("progress-bar", "progress_preview_click"): [
        {
            "last_action": "progress_change",
            "last_event": "progress_changed",
        }
    ],
}
