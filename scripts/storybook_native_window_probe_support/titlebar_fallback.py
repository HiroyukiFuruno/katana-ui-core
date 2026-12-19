from __future__ import annotations
from pathlib import Path


TITLEBAR_FALLBACK = 32
DEFAULT_FRAMES = "420"
DEFAULT_TRACE_DIR = Path("target/manual-ui-probe/native-77")
DEFAULT_HELPER_DIR = Path("target/manual-ui-probe/native-helper")
DEFAULT_MANIFEST = Path("docs/storybook-77ui-interaction-manifest.json")
DEFAULT_AUDIT = Path("target/storybook-live-interaction-audit.json")
DEFAULT_BINARY = Path("target/release/katana-ui-core-storybook")
PROCESS_NAME = "katana-ui-core-storybook"
MAIN_WINDOW_TITLE = "katana-ui-core Storybook"
MODAL_WINDOW_TITLE = "katana-ui-core Modal"
EXPECTED_TRACE_CONTRACTS: dict[str, list[dict[str, object]]] = {
    "text": [
        {
            "last_action": "select_text",
            "last_event": "text_selection_changed",
            "state_label": "selection=active",
            "text_selection_active": True,
        }
    ],
    "checkbox": [
        {
            "last_action": "checkbox_toggle",
            "last_event": "checked_changed",
            "state_label": "before=false after=true",
            "checkbox_0_checked": True,
            "checkbox_1_checked": True,
        }
    ],
    "progress-bar": [
        {
            "last_action": "progress_tick",
            "last_event": "progress_changed",
        }
    ],
    "tooltip": [
        {
            "last_action": "tooltip_hover",
            "last_event": "tooltip_opened",
            "state_label": "hover=true focus=true",
        },
        {
            "last_action": "tooltip_hover",
            "last_event": "tooltip_closed",
            "state_label": "hover=false focus=false",
        },
    ],
    "modal": [
        {
            "last_action": "modal_escape",
            "last_event": "modal_closed",
            "state_label": "open=false",
        }
    ],
    "tree-view": [
        {
            "last_action": "tree_scroll_retained",
            "last_event": "tree_scroll_offset_kept",
            "state_label": "scroll=retained",
        },
        {
            "last_action": "tree_click_toggle",
            "last_event": "tree_toggled",
        },
    ],
}
MATRIX_SCENARIOS: dict[str, list[str]] = {
    "text": [
        "text_drag_selection",
        "text_keyboard_copy",
        "text_keyboard_paste",
        "text_zero_distance_drag_no_selection",
    ],
    "checkbox": [
        "row_click",
        "checkbox_pointer_checks_both_rows",
        "checkbox_keyboard_toggle",
        "checkbox_keyboard_toggle_off",
        "checkbox_keyboard_focused_secondary_row",
        "checkbox_focus",
        "checkbox_hover_no_click_event",
        "checkbox_hover_secondary_row",
        "disabled_focus_keyboard_block",
        "checkbox_disabled_pointer_block",
    ],
    "progress-bar": [
        "progress_preview_click",
        "progress_timed_tick",
        "progress_timed_cycle",
        "progress_indeterminate_segment_motion",
    ],
    "tooltip": [
        "tooltip_idle_bubble_hidden_until_hover",
        "tooltip_anchor_hover_open",
        "tooltip_hover_idempotent",
        "tooltip_hover_leave_close",
        "tooltip_focus_open",
    ],
    "modal": [
        "modal_keyboard_escape",
        "modal_escape_removes_surface",
        "modal_escape_after_close_idempotent",
        "modal_focus_trap",
    ],
    "tree-view": [
        "preview_click",
        "tree_keyboard_select",
        "tree_focus_item",
        "tree_hover_item",
        "tree_view_context_menu",
        "tree_scroll_retained",
    ],
    "color-picker-rgba": [
        "color_picker_alpha_drag",
    ],
}
MATRIX_PRESETS: dict[tuple[str, str], int] = {
    ("checkbox", "disabled_focus_keyboard_block"): 2,
    ("checkbox", "checkbox_disabled_pointer_block"): 2,
    ("progress-bar", "progress_indeterminate_segment_motion"): 4,
    ("color-picker-rgba", "color_picker_alpha_drag"): 4,
}
