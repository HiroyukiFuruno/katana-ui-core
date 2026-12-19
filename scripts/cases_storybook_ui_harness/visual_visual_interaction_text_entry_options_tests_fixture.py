from .text import write_text


def write_visual_visual_interaction_text_entry_options_tests_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_text_entry_options_tests.rs",
        "fn text_input_inspector_options_mutate_value_slot_icon_and_blocking_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    text_input.leading_slot.icon=search-svg;\n"
        "}\n"
        "fn text_area_inspector_options_mutate_multiline_scroll_slot_and_blocking_semantic_state() {\n"
        "    text_area.horizontal_scrollbar_visible=true;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_foundation_options_tests.rs",
        "fn text_inspector_options_mutate_role_script_metrics_and_wrap_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    text.script=jp+emoji;\n"
        "}\n"
        "fn progress_bar_inspector_options_mutate_progress_loading_tone_and_size_semantic_state() {\n"
        "    progress_bar.percent=82;\n"
        "}\n"
        "fn loading_indicator_inspector_options_mutate_animation_label_tone_and_size_semantic_state() {\n"
        "    loading_dots.dot_count=5;\n"
        "    spinner.animation_state=Paused;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_foundation_extra_options_tests.rs",
        "fn foundation_extra_inspector_options_mutate_theme_key_cap_and_motion_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    theme.color.accent=green;\n"
        "    key_cap.theme.color=accent;\n"
        "    motion.reduced_policy=ForceReduced;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_skeleton_options_tests.rs",
        "fn skeleton_inspector_options_mutate_shape_motion_size_and_a11y_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    skeleton.line_thickness=12;\n"
        "    skeleton.reduced_motion=true;\n"
        "    skeleton.aspect_ratio=16:9;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_split_pane_options_tests.rs",
        "fn split_pane_inspector_options_mutate_axis_ratio_bounds_and_resize_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    split_pane.ratio_percent=64;\n"
        "    split_pane.handle_width_px=10;\n"
        "    split_pane.resize_mode=KeyboardOnly;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_layout_options_tests.rs",
        "fn layout_inspector_options_mutate_axis_gap_alignment_and_overflow_semantic_state() {\n"
        "    assert_layout_option_state;\n"
        "    assert_inspector_option_state_with_event;\n"
        "    layout_option_changed;\n"
        "    row.alignment=center;\n"
        "    grid.overflow=scroll;\n"
        "    scroll_area.overflow=scroll;\n"
        "    align_center.alignment=center;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_primitive_options_tests.rs",
        "fn primitive_inspector_options_mutate_variant_tone_size_and_theme_slot_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    divider.variant=alternate;\n"
        "    color_swatch.tone=accent;\n"
        "    slide_control.theme.slot=custom;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_binary_choice_options_tests.rs",
        "fn binary_choice_inspector_options_mutate_selected_disabled_focus_and_checked_semantic_state() {\n"
        "    checkbox.checked=true;\n"
        "    radio.focus=visible;\n"
        "    toggle.disabled=true;\n"
        "    segmented_toggle.selected=true;\n"
        "    assert_component_state(page, setting, &state.screen_state);\n"
        "    checkbox_state_snapshot;\n"
        "    radio_state_snapshot;\n"
        "    assert_binary_component_state;\n"
        "    state.common.disabled;\n"
        "    state.interaction.focused;\n"
        "    settings_disabled;\n"
        "    selection_settings_changed;\n"
        "}\n"
        "fn binary_choice_disabled_option_blocks_preview_mutation() {\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_icon_options_tests.rs",
        "fn icon_inspector_options_mutate_svg_source_role_paint_and_token_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    icon.svg_source=custom-svg;\n"
        "    icon.paint_policy=currentColor;\n"
        "    icon.theme_token=muted;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_options_tests.rs",
        "fn closeable_tab_strip_inspector_options_mutate_active_overflow_pin_and_group_semantic_state() {\n"
        "    tabs.active=settings;\n"
        "    tabs.pinned=true left-fixed;\n"
        "    tabs.group=Docs;\n"
        "    tabs.overflow=menu;\n"
        "    assert_closeable_tab_event;\n"
        "    state.screen_state.last_action;\n"
        "    state.screen_state.last_event;\n"
        "    starts_with(\"closeable_tab\");\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_options_tests.rs",
        "fn tabs_inspector_options_mutate_tab_model_state() {\n"
        "    tabs.count=6 active=notes.md;\n"
        "    tabs.pinned=true left-fixed;\n"
        "    tabs.group=Docs;\n"
        "    tabs.overflow=menu;\n"
        "    tabs.active_scroll=follow;\n"
        "    assert_tabs_option_event;\n"
        "    state.screen_state.last_action;\n"
        "    state.screen_state.last_event;\n"
        "    starts_with(\"closeable_tab\");\n"
        "}\n",
    )
