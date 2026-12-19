from .text import write_text


def write_visual_screen_state_setting_semantics_fixture(root):
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/screen_state_setting_semantics.rs",
        "fn semantic_setting_state() {\n"
        "    \"toolbar\"; \"settings-list\"; \"color-picker-rgba\";\n"
        "    \"theme-tokens\";\n"
        "    \"text\"; \"skeleton\"; \"loading-dots\"; \"spinner\";\n"
        "    \"key-cap\"; \"motion\";\n"
        "    \"progress-bar\";\n"
        "    \"split-pane\";\n"
        "    \"scroll-area\"; \"align-center\";\n"
        "    \"divider\"; \"spacer\"; \"color-swatch\"; \"slide-control\";\n"
        "    \"checkbox\"; \"radio\"; \"toggle\"; \"segmented-toggle\";\n"
        "    \"icon\";\n"
        "    \"text-input\"; \"text-area\";\n"
        "    \"badge\"; \"banner\"; \"card\"; \"empty-state\";\n"
        "    \"toast-stack-manager\"; \"notification-toast\";\n"
        "    \"hover-card\"; \"menu\"; \"form-field\"; \"breadcrumb\";\n"
        "    \"side-menu\"; \"list\"; \"collapsible-panel\"; \"tree-view\";\n"
        "    \"panel\";\n"
        "    \"virtualization\"; \"search-control-strip\";\n"
        "    \"status-bar\";\n"
        "    \"chip\";\n"
        "    \"attachment-chip\"; \"chip-group\";\n"
        "    \"command-palette\";\n"
        "    \"shortcut-cheatsheet\";\n"
        "    \"context-menu\"; \"startup-state-panel\"; \"code-diff\";\n"
        "    \"shortcut-combo\"; \"skeleton-cluster\";\n"
        "    \"window-control-button-group\"; \"accordion\";\n"
        "    \"tooltip\"; \"popover\"; \"modal\"; \"modal-overlay\";\n"
        "    \"diagnostics-list\";\n"
        "    \"dynamic-array-editor\"; \"drag-and-drop\";\n"
        "    \"combo-box\"; \"select-box\"; \"selection-list\";\n"
        "    \"menu-button\"; \"search-box\";\n"
        "    toolbar.action.disabled=true;\n"
        "    settings_list.control.options=4;\n"
        "    settings_list.label=Workspace settings;\n"
        "    settings_list.dirty=Highlight;\n"
        "    settings_list.section.description=visible;\n"
        "    settings_list.field.label=Font size;\n"
        "    settings_list.control.kind=Number;\n"
        "    color_picker.eyedropper=storybook-eyedropper;\n"
        "    color_picker.rgba=rgba(64,128,255,.8);\n"
        "    color_picker.color_area=saturation/value;\n"
        "    color_picker.trigger.border=false;\n"
        "    text.script=jp+emoji;\n"
        "    skeleton.aspect_ratio=16:9;\n"
        "    progress_bar.percent=82;\n"
        "    loading_dots.dot_count=5;\n"
        "    spinner.animation_state=Paused;\n"
        "    theme.color.accent=green;\n"
        "    key_cap.theme.color=accent;\n"
        "    motion.reduced_policy=ForceReduced;\n"
        "    split_pane.resize_mode=KeyboardOnly;\n"
        "    scroll_area.overflow=scroll;\n"
        "    align_center.alignment=center;\n"
        "    divider.variant=alternate;\n"
        "    color_swatch.tone=accent;\n"
        "    slide_control.theme.slot=custom;\n"
        "    checkbox.checked=true;\n"
        "    radio.focus=visible;\n"
        "    toggle.disabled=true;\n"
        "    segmented_toggle.selected=true;\n"
        "    icon.svg_source=custom-svg;\n"
        "    icon.paint_policy=currentColor;\n"
        "    icon.theme_token=muted;\n"
        "    text_input.value=typed 日本語;\n"
        "    text_area.resize_enabled=true;\n"
        "    badge.leading_icon=dot;\n"
        "    banner.leading_icon=custom;\n"
        "    toast_stack.duration=custom;\n"
        "    notification_toast.action=visible;\n"
        "    list.virtualization=visible_range;\n"
        "    collapsible_panel.resize_handle=true;\n"
        "    hover_card.pointer_follow=true;\n"
        "    panel.horizontal_scroll=changed;\n"
        "    panel.nested_state=independent;\n"
        "    menu.selected_index=1;\n"
        "    menu.panel_placement=resolved;\n"
        "    form_field.helper_text=long;\n"
        "    breadcrumb.crumb_action=callback;\n"
        "    side_menu.hover_expansion=true;\n"
        "    tree.context_menu=enabled;\n"
        "    tooltip.open=true;\n"
        "    popover.placement=edge;\n"
        "    modal.focus=first;\n"
        "    modal_overlay.dismiss=outside;\n"
        "    card.child_state=changed;\n"
        "    empty_state.actions=Primary+Secondary;\n"
        "    virtualization.viewport.offset=1260;\n"
        "    virtualization.overscan=4;\n"
        "    search_control.regex=true;\n"
        "    search_control.query=heading;\n"
        "    search_control.result_count=0;\n"
        "    status_bar.segment_a11y=custom;\n"
        "    chip.a11y_label=Filter chip;\n"
        "    attachment.retry=visible;\n"
        "    chip_group.overflow_trigger_width=32;\n"
        "    command_palette.provider_group=workspace/editor/app;\n"
        "    shortcut_cheatsheet.query=カテゴリ;\n"
        "    context_menu.placement_used=AboveEnd;\n"
        "    startup_state.retry=true;\n"
        "    code_diff.scroll_sync=false;\n"
        "    shortcut_combo.platform_display=MacOS;\n"
        "    skeleton_cluster.reduced_motion=true;\n"
        "    window_control.visibility=Hover;\n"
        "    accordion.trigger_area=full-row;\n"
        "    diagnostics.bulk_action=Apply;\n"
        "    array.order=2,1,3;\n"
        "    array.theme_row=accent;\n"
        "    drag.drop_indicator=after;\n"
        "    drag.keyboard_draggable=true;\n"
        "    combo.outside_click_dismiss=true;\n"
        "    selection_list.more_row=true;\n"
        "    menu_button.select_action=callback;\n"
        "    search_box.regex_case=true/true;\n"
        "}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/screen_state.rs",
        "fn register() { semantic_setting_state(page, option); }\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/text_input_screen_state.rs",
        "struct TextInputStateStore { instances: BTreeMap<&'static str, TextInputRuntimeState> }\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_input.rs",
        "fn register_text_input_readonly_block() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/text_area_screen_state.rs",
        "const DEFAULT_TEXT_AREA_INSTANCE: &str = \"text-area.preview\";\n"
        "struct TextAreaStateStore { instances: BTreeMap<&'static str, TextAreaRuntimeState> }\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area.rs",
        "fn text_area_runtime_mut_for() {}\n"
        "fn text_area_runtime_for() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_scroll.rs",
        "fn text_area_runtime_mut_for() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/screen_state_text_area_queries.rs",
        "fn text_area_runtime_for() {}\n",
    )
