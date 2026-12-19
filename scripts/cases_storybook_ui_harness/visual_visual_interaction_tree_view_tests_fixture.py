from .text import write_text


def write_visual_visual_interaction_tree_view_tests_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tree_view_tests.rs",
        "fn tree_view_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    tree_click_toggle;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn tree_view_context_menu_keeps_instance_state_isolated() {\n"
        "    tree_context_menu;\n"
        "    apply_context_click_for_test();\n"
        "}\n"
        "fn tree_view_setting_action_keeps_instance_setting_isolated() {\n"
        "    tree.context_menu=enabled;\n"
        "    layout_metrics::inspector_setting_row_hit_rect();\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_tests.rs",
        "fn menu_window_interaction_keeps_open_select_shortcut_instance_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    menu_open;\n"
        "    menu_select;\n"
        "    menu_shortcut_activate;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn menu_shortcut_activation_keeps_instance_state_isolated() {}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_breadcrumb_state_tests.rs",
        "fn breadcrumb_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    breadcrumb_selected_index;\n"
        "    route=2;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_status_bar_state_tests.rs",
        "fn status_bar_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    status_bar_segment_popover;\n"
        "    open_popover=progress;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_toolbar_state_tests.rs",
        "fn toolbar_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    tool_toggle;\n"
        "    hovered_toolbar_action_index;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn toolbar_window_interaction_disabled_action_does_not_mutate_state() {\n"
        "    ACTION_DISABLED_PRESET_INDEX;\n"
        "    component_body_pixel_diff();\n"
        "}\n"
        "fn toolbar_window_interaction_disabled_split_does_not_mutate_state() {\n"
        "    SPLIT_DISABLED_PRESET_INDEX;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_tabs_state_tests.rs",
        "fn tabs_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    TabsScreenAction::AddTab;\n"
        "    TabsScreenAction::TogglePinActive;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_state_tests.rs",
        "fn closeable_tab_strip_window_interaction_keeps_instance_state_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    TabsScreenAction::AddTab;\n"
        "    TabsScreenAction::CloseActive;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_context_menu_tests.rs",
        "fn context_menu_preview_submenu_and_item_selection_use_real_core_actions() {\n"
        "    apply_context_click_for_test();\n"
        "    dedicated_context_menu_popup::insert_row_rect();\n"
        "    dedicated_context_menu_popup::submenu_link_rect();\n"
        "    context_menu_submenu_opened;\n"
        "    context_menu_item_selected;\n"
        "}\n"
        "fn context_menu_window_interaction_keeps_context_action_instance_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    apply_context_click_for_test();\n"
        "    dedicated_context_menu_popup::insert_row_rect();\n"
        "    dedicated_context_menu_popup::submenu_link_rect();\n"
        "    context_menu_select_item;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/window_interaction/context_click.rs",
        "fn context_menu_command_at() {}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/screen_state_context_menu.rs",
        "fn register_context_menu_submenu() { ContextMenuAction::OpenSubmenu; }\n"
        "fn register_context_menu_select_link() { ContextMenuAction::Activate; }\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_closeable_tab_strip_context_tests.rs",
        "fn closeable_tab_strip_tab_context_menu_applies_workspace_tab_commands() {\n"
        "    CLOSE_OTHERS_INDEX;\n"
        "    CLOSE_ALL_INDEX;\n"
        "    CLOSE_RIGHT_INDEX;\n"
        "    CLOSE_LEFT_INDEX;\n"
        "    NEW_GROUP_INDEX;\n"
        "    MOVE_TO_GROUP_INDEX;\n"
        "    apply_context_click_for_test();\n"
        "    click_tab_context_command();\n"
        "}\n"
        "fn closeable_tab_strip_context_menu_keeps_pinned_tabs_fixed_until_unpinned() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/visual_interaction_menu_button_tests.rs",
        "fn menu_button_hover_draws_shared_button_family_border_token() {"
        "hover_border;"
        "ThemeSnapshot::dark;"
        "}\n",
    )
