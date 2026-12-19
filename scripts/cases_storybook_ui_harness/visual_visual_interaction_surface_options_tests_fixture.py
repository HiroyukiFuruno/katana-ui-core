from .text import write_text


def write_visual_visual_interaction_surface_options_tests_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_surface_options_tests.rs",
        "fn badge_inspector_options_mutate_status_size_icon_and_variant_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    badge.leading_icon=dot;\n"
        "}\n"
        "fn card_inspector_options_mutate_slot_click_and_child_semantic_state() {\n"
        "    card.child_state=changed;\n"
        "}\n"
        "fn empty_state_inspector_options_mutate_content_alignment_and_action_semantic_state() {\n"
        "    empty_state.actions=Primary+Secondary;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_banner_options_tests.rs",
        "fn banner_inspector_options_mutate_feedback_details_icon_and_placement_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    banner.severity=warning;\n"
        "    banner.details=expanded;\n"
        "    banner.leading_icon=custom;\n"
        "    banner.placement=sticky;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_feedback_options_tests.rs",
        "fn feedback_inspector_options_mutate_severity_duration_action_and_dismiss_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    toast_stack.duration=custom;\n"
        "    notification_toast.action=visible;\n"
        "    notification_toast.dismiss=true;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_collection_options_tests.rs",
        "fn collection_inspector_options_mutate_list_collapsible_hover_and_panel_semantic_state() {\n"
        "    assert_collection_option_state;\n"
        "    assert_inspector_option_state_with_event;\n"
        "    panel_active_select;\n"
        "    panel_scrollbar_hide;\n"
        "    list.virtualization=visible_range;\n"
        "    collapsible_panel.resize_handle=true;\n"
        "    hover_card.pointer_follow=true;\n"
        "    panel.horizontal_scroll=changed;\n"
        "    panel.nested_state=independent;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_navigation_options_tests.rs",
        "fn navigation_inspector_options_mutate_menu_form_breadcrumb_side_and_tree_semantic_state() {\n"
        "    assert_navigation_option_state;\n"
        "    breadcrumb_click;\n"
        "    field_validate;\n"
        "    form_field_helper_text;\n"
        "    menu.selected_index=1;\n"
        "    menu.panel_placement=resolved;\n"
        "    form_field.helper_text=long;\n"
        "    breadcrumb.crumb_action=callback;\n"
        "    side_menu.hover_expansion=true;\n"
        "    tree.context_menu=enabled;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_overlay_options_tests.rs",
        "fn tooltip_inspector_options_mutate_overlay_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    tooltip.open=true;\n"
        "}\n"
        "fn popover_inspector_options_mutate_overlay_semantic_state() {\n"
        "    popover.placement=edge;\n"
        "}\n"
        "fn modal_inspector_options_mutate_overlay_semantic_state() {\n"
        "    modal.focus=first;\n"
        "}\n"
        "fn modal_overlay_inspector_options_mutate_overlay_semantic_state() {\n"
        "    modal_overlay.dismiss=outside;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_toolbar_options_tests.rs",
        "fn toolbar_inspector_options_mutate_action_split_and_group_semantic_state() {\n"
        "    assert_inspector_option_contract_state;\n"
        "    toolbar.action.disabled=true;\n"
        "    toolbar.split.a11y=Open menu;\n"
        "}\n",
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/visual_interaction_settings_list_options_tests.rs",
        "fn settings_list_inspector_options_mutate_field_control_and_reset_semantic_state() {\n"
        "    settings_list.control.options=4;\n"
        "    settings_list.label=Workspace settings;\n"
        "    settings_list.dirty=Highlight;\n"
        "    settings_list.section.description=visible;\n"
        "    settings_list.field.label=Font size;\n"
        "    settings_list.control.kind=Number;\n"
        "    settings_list.reset=default;\n"
        "    assert_settings_list_runtime;\n"
        "    option_state();\n"
        "    options.label_workspace;\n"
        "    options.density_compact;\n"
        "    options.dirty_highlight;\n"
        "    options.sections_app_lint;\n"
        "    options.section_label_editor;\n"
        "    options.section_description_visible;\n"
        "    options.section_icon_gear;\n"
        "    options.field_count;\n"
        "    options.section_footer_policy;\n"
        "    options.section_collapsible;\n"
        "    options.default_collapsed;\n"
        "    options.field_label_font_size;\n"
        "    options.field_description_visible;\n"
        "    options.control_kind_number;\n"
        "    options.control_option_count;\n"
        "    options.custom_control_button;\n"
        "    options.value_changed;\n"
        "    options.reset_default;\n"
        "}\n"
        "fn settings_list_window_interaction_keeps_query_field_collapse_and_reset_instance_isolated() {\n"
        "    state.select_instance(PRIMARY_INSTANCE);\n"
        "    state.select_instance(SECONDARY_INSTANCE);\n"
        "    settings_filter_update_collapse;\n"
        "    settings_field_changed;\n"
        "    settings_update_field;\n"
        "    settings_reset_field;\n"
        "    has_dirty_font_size;\n"
        "    has_query_filter;\n"
        "    has_collapsed_chat_section;\n"
        "    component_body_pixel_diff();\n"
        "}\n",
    )
