from __future__ import annotations



def acceptance_checks_for(page: str) -> list[str]:
    if page == "text":
        return [
            "text_drag_selection",
            "text_keyboard_copy",
            "text_keyboard_paste",
            "text_zero_distance_drag_no_selection",
        ]
    if page == "checkbox":
        return [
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
        ]
    if page == "progress-bar":
        return [
            "progress_preview_click",
            "progress_timed_tick",
            "progress_timed_cycle",
            "progress_indeterminate_segment_motion",
        ]
    if page == "tooltip":
        return [
            "preview_click",
            "tooltip_anchor_hover_open",
            "tooltip_hover_idempotent",
            "tooltip_hover_leave_close",
            "tooltip_idle_bubble_hidden_until_hover",
            "tooltip_focus_open",
            "tooltip_window_hover_clear_close",
            "tooltip_hover_bubble_geometry",
        ]
    if page == "modal":
        return [
            "preview_click",
            "modal_keyboard_escape",
            "modal_escape_removes_surface",
            "modal_escape_after_close_idempotent",
            "modal_focus_trap",
        ]
    if page == "tree-view":
        return [
            "preview_click",
            "tree_keyboard_select",
            "tree_focus_item",
            "tree_hover_item",
            "tree_view_context_menu",
            "tree_scroll_retained",
        ]
    return [f"{page}_manual_check"]
