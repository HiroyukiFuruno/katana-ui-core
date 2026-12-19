from __future__ import annotations



LAYOUT_CONTRACTS = (
(
    "text-entry option semantic state",
    "visual_interaction_text_entry_options_tests.rs",
    (
        "text_input_inspector_options_mutate_value_slot_icon_and_blocking_semantic_state",
        "text_area_inspector_options_mutate_multiline_scroll_slot_and_blocking_semantic_state",
        "assert_inspector_option_contract_state",
        "text_input.leading_slot.icon=search-svg",
        "text_area.horizontal_scrollbar_visible=true",
    ),
),
(
    "icon option semantic state",
    "visual_interaction_icon_options_tests.rs",
    (
        "icon_inspector_options_mutate_svg_source_role_paint_and_token_semantic_state",
        "assert_inspector_option_contract_state",
        "icon.svg_source=custom-svg",
        "icon.paint_policy=currentColor",
        "icon.theme_token=muted",
    ),
),
(
    "foundation option semantic state",
    "visual_interaction_foundation_options_tests.rs",
    (
        "text_inspector_options_mutate_role_script_metrics_and_wrap_semantic_state",
        "progress_bar_inspector_options_mutate_progress_loading_tone_and_size_semantic_state",
        "loading_indicator_inspector_options_mutate_animation_label_tone_and_size_semantic_state",
        "assert_inspector_option_state",
        "text.script=jp+emoji",
        "progress_bar.percent=82",
        "loading_dots.dot_count=5",
        "spinner.animation_state=Paused",
    ),
),
(
    "foundation extra option semantic state",
    "visual_interaction_foundation_extra_options_tests.rs",
    (
        "foundation_extra_inspector_options_mutate_theme_key_cap_and_motion_semantic_state",
        "assert_inspector_option_state",
        "theme.color.accent=green",
        "key_cap.theme.color=accent",
        "motion.reduced_policy=ForceReduced",
    ),
),
(
    "skeleton option semantic state",
    "visual_interaction_skeleton_options_tests.rs",
    (
        "skeleton_inspector_options_mutate_shape_motion_size_and_a11y_semantic_state",
        "assert_inspector_option_state",
        "skeleton.line_thickness=12",
        "skeleton.reduced_motion=true",
        "skeleton.aspect_ratio=16:9",
    ),
),
(
    "split-pane option semantic state",
    "visual_interaction_split_pane_options_tests.rs",
    (
        "split_pane_inspector_options_mutate_axis_ratio_bounds_and_resize_semantic_state",
        "assert_inspector_option_state",
        "split_pane.ratio_percent=64",
        "split_pane.handle_width_px=10",
        "split_pane.resize_mode=KeyboardOnly",
    ),
),
(
    "layout option semantic state",
    "visual_interaction_layout_options_tests.rs",
    (
        "layout_inspector_options_mutate_axis_gap_alignment_and_overflow_semantic_state",
        "assert_layout_option_state",
        "assert_inspector_option_state_with_event",
        "layout_option_changed",
        "row.alignment=center",
        "grid.overflow=scroll",
        "scroll_area.overflow=scroll",
        "align_center.alignment=center",
    ),
),
(
    "primitive option semantic state",
    "visual_interaction_primitive_options_tests.rs",
    (
        "primitive_inspector_options_mutate_variant_tone_size_and_theme_slot_semantic_state",
        "assert_inspector_option_state",
        "divider.variant=alternate",
        "color_swatch.tone=accent",
        "slide_control.theme.slot=custom",
    ),
),
(
    "binary choice option semantic state",
    "visual_interaction_binary_choice_options_tests.rs",
    (
        "binary_choice_inspector_options_mutate_selected_disabled_focus_and_checked_semantic_state",
        "binary_choice_disabled_option_blocks_preview_mutation",
        "checkbox.checked=true",
        "radio.focus=visible",
        "toggle.disabled=true",
        "segmented_toggle.selected=true",
        "assert_component_state(page, setting, &state.screen_state)",
        "checkbox_state_snapshot",
        "radio_state_snapshot",
        "assert_binary_component_state",
        "state.common.disabled",
        "state.interaction.focused",
        "settings_disabled",
        "selection_settings_changed",
    ),
),
)
