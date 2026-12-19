from .text import write_text


def write_visual_preset_tab_scroll_fixture(root):
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/preset_tab_scroll.rs",
        "fn max_scroll_x_for_page() {}\n"
        "fn scroll_delta() { clamp_offset(); viewport_rect(); visible_index_range(); }\n"
        "fn ensure_index_visible() {\n"
        "    if tab_left < offset {}\n"
        "    if tab_right > offset + viewport_width() {}\n"
        "}\n"
        "fn active_index_scroll_x() {}\n"
        "fn hit_index_at() {\n"
        "    viewport.contains(x, y);\n"
        "    visual_rect_for_index(page, index, false, scroll_x);\n"
        "    rect.contains(x, y);\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/preset_tabs.rs",
        "fn draw() { canvas.with_clip(); preset_tab_label::fit(); }\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/preset_tab_label.rs",
        "fn fit() { measure_width(); }\n"
        "const TRUNCATION_MARKER: &str = \"...\";\n"
        "fn measured_width_for_test() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_preset_tab_scroll_tests.rs",
        "fn overflowing_preset_tabs_have_horizontal_scroll_range() {}\n"
        "fn visible_preset_tab_rects_stay_fully_inside_viewport() {}\n"
        "fn rendered_preset_tabs_are_clipped_at_preview_right_edge() {\n"
        "    pixel_at(&canvas);\n"
        "}\n"
        "fn external_preset_selection_scrolls_current_tab_into_view() {\n"
        "    state.select_preset(last_preset);\n"
        "    active_tab_is_inside_viewport();\n"
        "}\n"
        "fn clicking_scrolled_preset_tab_uses_logical_tab_index() {}\n"
        "fn wheel_over_preset_tabs_scrolls_tabs_without_scrolling_root() {\n"
        "    apply_scroll_delta_at_for_test();\n"
        "    state.scroll_y;\n"
        "}\n"
        "fn external_render_preset_scrolls_active_overflow_tab_into_view() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_inspector_option_contract_tests.rs",
            "fn inspector_settings_rows_include_every_option_contract_for_each_story() {"
            "fn inspector_setting_rows_apply_each_clicked_option_contract() {"
            "fn inspector_setting_rows_repaint_representative_preview_contracts() {"
            "fn button_option_controls_match_storybook_option_contract() {"
        "StorybookButtonOptionControl::all();"
        "control.setting_name();"
        "}"
            "fn button_inspector_controls_apply_each_button_option_contract() {"
        "button_options::control_rect();"
        "StorybookButtonOptionControl::all();"
        "control.setting_name();"
        "}"
        "fn text_entry_inspector_rows_select_matching_preset_tabs() {"
        "state.preset_index;"
        "text_area.vertical_scrollbar_visible;"
        "text_area.horizontal_scrollbar_visible;"
        "}"
        "StoryCatalog.examples();"
        "storybook_ui_option_contract::options_for_page();"
        "inspector_rows::settings_rows();"
        "apply_click(&mut state;"
        "option.after;"
        "setting_is_visible();"
        "ROW_MAX_CHARS;"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_inspector_button_preset_tests.rs",
        "fn button_inspector_rows_select_matching_preset_tabs() {"
        "button_options::preset_index_for_control();"
        "state.preset_index;"
        "}\n"
        "fn button_inspector_rows_apply_action_event_and_state_for_every_button_page() {"
        "button_option_apply;"
        "button_option_changed;"
        "control.state_label(state.screen_state.button_options);"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_inspector_preset_follow_tests.rs",
        "fn inspector_rows_select_preset_tabs_for_every_non_button_option() {"
        "expected_preset_index(page, option.setting, option_index);"
        "state.preset_index;"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_inspector_text_entry_preset_tests.rs",
        "fn inspector_rows_select_matching_preset_tabs_for_option_focused_pages() {"
        "state.preset_index;"
        "text_area.vertical_scrollbar_visible;"
        "text_area.horizontal_scrollbar_visible;"
        "text_area.leading_slot.icon;"
        "text_area.trailing_icon_buttons;"
        "text_area.clear_action;"
        "tabs.active_scroll;"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_inspector_fallback_status_tests.rs",
        "fn required_page_inspector_options_do_not_use_generic_fallback_status() {"
        "assert_not_generic_inspector_fallback();"
        "option.after;"
        "option.setting, state.screen_state.state_label;"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/dedicated.rs",
        'fn draw_page(page: &str) { match page { "text" => text(), "button" => button(), _ => draw() } }\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_text_tests.rs",
        'fn text_presets_render_distinct_bodies() { let page = "text"; }\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_button_tests.rs",
        'fn button_presets_render_distinct_bodies() { let page = "button"; }\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_center_tests.rs",
        "fn button_label_center_uses_measured_text_width() {"
        "measure_button_label_width();"
        "centered_label_x_for_test();"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_button_instance_tests.rs",
        "fn button_family_window_interaction_keeps_instance_state_isolated_across_presets() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    StorybookButtonOptionControl::Label;\n"
        "    button_option_apply;\n"
        "    button_pressed;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
