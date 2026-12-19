from __future__ import annotations
from .full_sweep_matrix_checks import INPUT_CONTRACTS
from .titlebar_fallback import EXPECTED_TRACE_CONTRACTS


INTERACTION_CONTRACTS = {
    ("progress-bar", "progress_timed_tick"): [
        {
            "last_action": "progress_tick",
            "last_event": "progress_changed",
            "progress_percent__min": 82,
        }
    ],
    ("progress-bar", "progress_timed_cycle"): [
        {
            "last_action": "progress_tick",
            "last_event": "progress_changed",
            "progress_percent": 0,
        }
    ],
    ("progress-bar", "progress_indeterminate_segment_motion"): [
        {
            "preset_index": 4,
            "last_action": "progress_tick",
            "last_event": "progress_changed",
            "progress_segment_width": 52,
        }
    ],
    ("tooltip", "tooltip_idle_bubble_hidden_until_hover"): [
        {
            "last_action": "none",
            "last_event": "none",
            "action_count": 0,
        }
    ],
    ("tooltip", "tooltip_anchor_hover_open"): [
        {
            "last_action": "tooltip_hover",
            "last_event": "tooltip_opened",
            "state_label": "hover=true focus=true",
        }
    ],
    ("tooltip", "tooltip_hover_idempotent"): [
        {
            "last_action": "tooltip_hover",
            "last_event": "tooltip_opened",
            "state_label": "hover=true focus=true",
            "action_count": 1,
        }
    ],
    ("tooltip", "tooltip_hover_leave_close"): EXPECTED_TRACE_CONTRACTS["tooltip"],
    ("tooltip", "tooltip_focus_open"): [
        {
            "last_action": "tooltip_focus",
            "last_event": "tooltip_focused",
            "state_label": "hover=true focus=true",
        }
    ],
    ("modal", "modal_keyboard_escape"): EXPECTED_TRACE_CONTRACTS["modal"],
    ("modal", "modal_escape_removes_surface"): EXPECTED_TRACE_CONTRACTS["modal"],
    ("modal", "modal_escape_after_close_idempotent"): [
        {
            "last_action": "modal_escape",
            "last_event": "modal_closed",
            "state_label": "open=false",
            "action_count": 1,
        }
    ],
    ("modal", "modal_focus_trap"): [
        {
            "last_action": "modal_focus_trap",
            "last_event": "modal_focused",
            "state_label": "focus=trapped",
        }
    ],
    ("tree-view", "preview_click"): [
        {
            "last_action": "tree_click_toggle",
            "last_event": "tree_toggled",
        }
    ],
    ("tree-view", "tree_keyboard_select"): [
        {
            "last_action": "tree_keyboard_select",
            "last_event": "tree_selected",
        }
    ],
    ("tree-view", "tree_focus_item"): [
        {
            "last_action": "tree_focus_item",
            "last_event": "tree_item_focused",
        }
    ],
    ("tree-view", "tree_hover_item"): [
        {
            "last_action": "tree_hover_item",
            "last_event": "hover_start",
        }
    ],
    ("tree-view", "tree_view_context_menu"): [
        {
            "last_action": "tree_context_menu",
            "last_event": "tree_context_opened",
            "state_label": "context_menu=open",
        }
    ],
    ("tree-view", "tree_scroll_retained"): [
        {
            "last_action": "tree_scroll_retained",
            "last_event": "tree_scroll_offset_kept",
            "state_label": "scroll=retained",
        }
    ],
    ("color-picker-rgba", "color_picker_alpha_drag"): [
        {
            "preset_index": 4,
            "last_action": "color_alpha_drag",
            "last_event": "alpha_changed",
            "state_label": "color_picker.alpha=188",
        }
    ],
}
EXPECTED_MATRIX_CONTRACTS = {**INPUT_CONTRACTS, **INTERACTION_CONTRACTS}
NO_STATE_MATRIX_SCENARIOS = {
    ("text", "text_keyboard_paste"),
    ("text", "text_zero_distance_drag_no_selection"),
}
