from .text import write_text


def write_visual_visual_interaction_color_picker_options_tests_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_color_picker_options_tests.rs",
        "fn color_picker_inspector_options_mutate_hue_alpha_block_and_callback_semantic_state() {\n"
        "    color_picker.rgba=rgba(64,128,255,.8);\n"
        "    color_picker.color_area=saturation/value;\n"
        "    color_picker.trigger.border=false;\n"
        "    color_picker.readonly.blocks_writes;\n"
        "    color_picker.disabled.blocks_focus;\n"
        "    assert_color_picker_runtime;\n"
        "    option_state();\n"
        "    options.panel_open;\n"
        "    options.blending_multiply;\n"
        "    options.color_area_visible;\n"
        "    options.trigger_large;\n"
        "    options.title_customized;\n"
        "    options.panel_scale_percent;\n"
        "    options.trigger_border;\n"
        "}\n"
        "fn color_picker_window_interaction_keeps_drag_value_callback_and_blocked_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    color_drag;\n"
        "    rgba_changed;\n"
        "    color_picker.rgba_label();\n"
        "    has_committed_color;\n"
        "    callback_action();\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn color_picker_readonly_and_disabled_preview_clicks_do_not_mutate_color() {\n"
        "    color_picker_readonly_blocked;\n"
        "    color_picker_disabled_blocked;\n"
        "    blocks_writes;\n"
        "    blocks_focus;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_virtualization_options_tests.rs",
        "fn virtualization_inspector_options_mutate_range_focus_and_measurement_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    virtualization.focused_index=42;\n"
        "    virtualization.measured_correction=+8;\n"
        "    virtualization.overscan=4;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_search_control_options_tests.rs",
        "fn search_control_inspector_options_mutate_match_replace_and_active_result_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    search_control.query=heading;\n"
        "    search_control.match_case=true;\n"
        "    search_control.result_count=0;\n"
        "    search_control.active_index=none;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_status_bar_options_tests.rs",
        "fn status_bar_inspector_options_mutate_segment_and_message_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    status_bar.progress_popover=true;\n"
        "    status_bar.segment_a11y=custom;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_chip_options_tests.rs",
        "fn chip_inspector_options_mutate_label_icon_variant_and_state_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    chip.leading_icon=tag;\n"
        "    chip.a11y_label=Filter chip;\n"
        "    chip.focused=true;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_chip_family_options_tests.rs",
        "fn attachment_chip_inspector_options_mutate_kind_status_and_retry_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    attachment.retry=visible;\n"
        "}\n"
        "fn chip_group_inspector_options_mutate_overflow_reorder_and_width_semantic_state() {\n"
        "    chip_group.overflow_trigger_width=32;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_command_palette_options_tests.rs",
        "fn command_palette_inspector_options_mutate_query_highlight_provider_semantic_state() {\n"
        "    settings_command_palette_option;\n"
        "    molecule_settings_changed;\n"
        "    state.screen_state.last_setting_value;\n"
        "    command_palette.query=theme;\n"
        "    command_palette.highlight=2;\n"
        "    command_palette.provider_group=workspace/editor/app;\n"
        "    assert_command_palette_runtime;\n"
        "    option_state();\n"
        "    command_palette.query();\n"
        "    command_palette.highlighted_index();\n"
        "    options.row_count;\n"
        "    options.provider_group_workspace_editor_app;\n"
        "    options.shortcut_display_visible;\n"
        "}\n"
        "fn command_palette_window_interaction_keeps_query_and_highlight_instance_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    command_palette.query=theme;\n"
        "    command_palette.highlight=2;\n"
        "    assert_command_palette_runtime;\n"
        "    option_state();\n"
        "    settings_command_palette_option;\n"
        "    molecule_settings_changed;\n"
        "    state.screen_state.last_setting_value;\n"
        "    command_palette.query();\n"
        "    command_palette.highlighted_index();\n"
        "    options.row_count;\n"
        "    options.provider_group_workspace_editor_app;\n"
        "    options.shortcut_display_visible;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/panel_in_panel_state_tests.rs",
        "fn panel_window_interaction_keeps_instance_scroll_and_nested_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    PanelChildKey::Details;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
