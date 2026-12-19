from __future__ import annotations
from pathlib import Path


LEDGER_PATH = Path("docs/storybook-77ui-deep-audit-ledger.md")
PRIORITY_ORDER_PATH = Path(
    "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-menu-priority-order.md"
)
REQUIRED_MANUAL_ACCEPTANCE_PAGES = (
    "text",
    "checkbox",
    "progress-bar",
    "tooltip",
    "modal",
    "tree-view",
)
REQUIRED_MANUAL_ACCEPTANCE_ORDER = {
    "text": 10,
    "checkbox": 20,
    "progress-bar": 30,
    "tooltip": 40,
    "modal": 50,
    "tree-view": 60,
}
REQUIRED_MANUAL_ACCEPTANCE_DEPENDENCIES = {
    "text": [],
    "checkbox": ["text"],
    "progress-bar": ["text"],
    "tooltip": ["text", "checkbox"],
    "modal": ["text", "checkbox", "tooltip"],
    "tree-view": ["text", "checkbox"],
}
REQUIRED_MANUAL_ACCEPTANCE_LAYERS = {
    "text": "foundation-text-selection",
    "checkbox": "binary-choice-state-display",
    "progress-bar": "feedback-motion-meter",
    "tooltip": "overlay-anchor-hover-focus",
    "modal": "overlay-modal-focus-dismiss",
    "tree-view": "selection-tree-scroll-context",
}
REQUIRED_MANUAL_ACCEPTANCE_OPERATIONS = {
    "text": ["pointer", "drag", "keyboard"],
    "checkbox": ["pointer", "keyboard", "focus", "hover"],
    "progress-bar": ["pointer", "timed_tick"],
    "tooltip": ["pointer", "hover", "focus"],
    "modal": ["pointer", "keyboard", "focus"],
    "tree-view": ["pointer", "keyboard", "focus", "hover", "scroll", "context_menu"],
}
REQUIRED_MANUAL_ACCEPTANCE_FRAMES = {
    "text": 1,
    "checkbox": 1,
    "progress-bar": 48,
    "tooltip": 1,
    "modal": 1,
    "tree-view": 1,
}
REQUIRED_MANUAL_ACCEPTANCE_CHECKS = {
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
        "checkbox_control_toggle_reset",
        "checkbox_focus",
        "preview_hover",
        "checkbox_hover_no_click_event",
        "checkbox_hover_secondary_row",
        "disabled_focus_keyboard_block",
        "checkbox_disabled_pointer_block",
        "checkbox_no_runtime_overlay_over_controls",
        "checkbox_controls_bottom_padding",
        "checkbox_disabled_snapshot_click_block",
        "checkbox_disabled_controls_are_muted",
        "checkbox_disabled_hover_is_muted",
        "checkbox_checked_preset_state_consistency",
        "checkbox_disabled_preset_state_consistency",
        "checkbox_focus_preset_state_consistency",
        "checkbox_checked_state_read_preserves_checked_state_metadata",
        "checkbox_disabled_state_read_control_is_blocked",
        "checkbox_focus_state_read_preserves_focus_state_metadata",
        "checkbox_initial_snapshot_state_consistency",
        "checkbox_focus_labels_visible",
        "checkbox_focus_single_active_row",
        "checkbox_inspector_options_are_labeled",
        "checkbox_modern_spacing",
        "checkbox_snapshot_state_consistency",
    ],
    "progress-bar": [
        "progress_preview_click",
        "progress_timed_tick",
        "progress_timed_cycle",
        "progress_indeterminate_segment_motion",
    ],
    "tooltip": [
        "preview_click",
        "tooltip_anchor_hover_open",
        "tooltip_hover_idempotent",
        "tooltip_hover_leave_close",
        "tooltip_idle_bubble_hidden_until_hover",
        "tooltip_focus_open",
        "tooltip_window_hover_clear_close",
        "tooltip_hover_bubble_geometry",
    ],
    "modal": [
        "preview_click",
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
}
