from .fixtures import write_text


def write_navigation_options(base):
    write_text(
        base / "visual_interaction_closeable_tab_strip_options_tests.rs",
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
        base / "visual_interaction_tabs_options_tests.rs",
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
    write_text(
        base / "visual_interaction_surface_options_tests.rs",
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
        base / "visual_interaction_feedback_options_tests.rs",
        "fn feedback_inspector_options_mutate_severity_duration_action_and_dismiss_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    toast_stack.duration=custom;\n"
        "    notification_toast.action=visible;\n"
        "    notification_toast.dismiss=true;\n"
        "}\n",
    )
    write_text(
        base / "visual_interaction_collection_options_tests.rs",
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
        base / "visual_interaction_navigation_options_tests.rs",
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
        base / "visual_interaction_banner_options_tests.rs",
        "fn banner_inspector_options_mutate_feedback_details_icon_and_placement_semantic_state() {\n"
        "    assert_inspector_option_state;\n"
        "    banner.severity=warning;\n"
        "    banner.details=expanded;\n"
        "    banner.leading_icon=custom;\n"
        "    banner.placement=sticky;\n"
        "}\n",
    )
    write_text(
        base / "visual_interaction_overlay_options_tests.rs",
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
