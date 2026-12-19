from .text import write_text


def write_visual_visual_interaction_binary_choice_state_tests_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_binary_choice_state_tests.rs",
        "fn checkbox_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(CHECKBOX_PRIMARY_INSTANCE);\n"
        "    state.select_instance(CHECKBOX_SECONDARY_INSTANCE);\n"
        "    checkbox_toggle;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn checkbox_window_interaction_disabled_toggle_does_not_mutate_state() {\n"
        "    DISABLED_PRESET_INDEX;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn radio_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(RADIO_PRIMARY_INSTANCE);\n"
        "    state.select_instance(RADIO_SECONDARY_INSTANCE);\n"
        "    radio_select;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_dynamic_array_editor_state_tests.rs",
        "fn dynamic_array_editor_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    array_add;\n"
        "    array_reorder;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_drag_and_drop_state_tests.rs",
        "fn drag_and_drop_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    dragging=true;\n"
        "    committed=true;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_text_input_state_tests.rs",
        "fn text_input_preset_tab_switching_keeps_runtime_state_isolated() {}\n"
        "fn text_input_keyboard_routes_to_selected_instance_state() {\n"
        "    state.select_instance(\"text-input.primary\");\n"
        "    state.select_instance(\"text-input.secondary\");\n"
        "    apply_text_input_key();\n"
        "    text_input_value_for();\n"
        "    assert_ne!();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_text_area_state_tests.rs",
        "fn text_area_state_store_keeps_instance_value_focus_and_caret_isolated() {}\n"
        "fn text_area_keyboard_routes_to_selected_instance_state() {\n"
        "    state.select_instance(\"text-area.primary\");\n"
        "    state.select_instance(\"text-area.secondary\");\n"
        "    apply_text_area_key();\n"
        "    text_area_value_for();\n"
        "    assert_ne!();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_toggle_state_tests.rs",
        "fn toggle_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    toggle_change;\n"
        "    checked=true;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn toggle_window_interaction_disabled_click_does_not_mutate_state() {\n"
        "    DISABLED_PRESET_INDEX;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_segmented_toggle_state_tests.rs",
        "fn segmented_toggle_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    segment_select;\n"
        "    segment=1;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn segmented_toggle_window_interaction_disabled_click_does_not_mutate_state() {\n"
        "    DISABLED_PRESET_INDEX;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_hover_tests.rs",
        "fn hover_draws_visible_border_for_all_button_surfaces() {"
        "hover_border;"
        '"must not use text color";'
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_selection_instance_tests.rs",
        "fn select_box_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn combo_box_window_interaction_keeps_instance_state_isolated() {}\n"
        "fn search_box_window_interaction_keeps_instance_state_isolated() {}\n"
        "fn selection_list_window_interaction_keeps_instance_state_isolated() {}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_selection_list_preset_tests.rs",
        "fn selection_list_window_interaction_keeps_instance_state_isolated_across_presets() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    state.select_preset(MULTI_PRESET);\n"
        "    selection_list_multi_mask;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_side_menu_tests.rs",
        "fn side_menu_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    side_menu_select;\n"
        "    route=1 focus=1;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
