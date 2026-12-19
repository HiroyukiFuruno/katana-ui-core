use super::*;

#[test]
fn text_area_exposes_leaf_presets_options_and_multiline_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!(
        &[
            "chat composer",
            "newline key",
            "wrap policy",
            "resize handle",
            "auto grow",
            "vertical scroll",
            "horizontal scroll",
            "tab behavior",
            "vertical scrollbar",
            "horizontal scrollbar",
            "leading svg",
            "icon callbacks",
            "clear action",
            "value",
            "placeholder",
            "font role",
            "disabled",
            "readonly",
            "invalid",
            "min rows",
            "max rows",
            "ime",
            "leading slot",
            "trailing slot",
        ],
        presets
    );
    assert_eq!("text_area_type", spec.action);
    assert_eq!("text_area_changed", spec.event);
    assert_eq!("text_area.resize_enabled", spec.option);
    assert_eq!("resize=true", spec.state);
}

#[test]
fn text_area_inspector_displays_text_area_option_contract() -> Result<(), String> {
    let rows = inspector_setting_rows()?;

    for option in [
        "text_area.submit_key",
        "text_area.newline_key",
        "text_area.tab_behavior",
        "text_area.auto_grow",
        "text_area.wrap_policy",
        "text_area.resize_enabled",
        "text_area.vertical_scroll_enabled:...",
        "text_area.horizontal_scroll_enable...",
        "text_area.vertical_scrollbar_visib...",
        "text_area.horizontal_scrollbar_vis...",
        "text_area.leading_slot.icon",
        "text_area.trailing_icon_buttons",
        "text_area.clear_action",
        "text_area.value",
        "text_area.placeholder",
        "text_area.font_role",
        "text_area.disabled",
        "text_area.readonly",
        "text_area.invalid",
        "text_area.min_rows",
        "text_area.max_rows",
        "text_area.ime_enabled",
        "text_area.leading_slot_reserved: f...",
        "text_area.trailing_slot_reserved: ...",
    ] {
        assert!(
            rows.iter().any(|row| row.contains(option)),
            "missing text-area inspector row for {option}"
        );
    }
    Ok(())
}

#[test]
fn text_area_presets_render_distinct_multiline_bodies() {
    let chat = StorybookVisual.render_preset(DARK_THEME, PAGE, CHAT_PRESET, 0);
    let newline = StorybookVisual.render_preset(DARK_THEME, PAGE, NEWLINE_PRESET, 0);
    let wrap = StorybookVisual.render_preset(DARK_THEME, PAGE, WRAP_PRESET, 0);
    let resize = StorybookVisual.render_preset(DARK_THEME, PAGE, RESIZE_PRESET, 0);
    let auto_grow = StorybookVisual.render_preset(DARK_THEME, PAGE, AUTO_GROW_PRESET, 0);
    let vertical = StorybookVisual.render_preset(DARK_THEME, PAGE, VERTICAL_SCROLL_PRESET, 0);
    let horizontal = StorybookVisual.render_preset(DARK_THEME, PAGE, HORIZONTAL_SCROLL_PRESET, 0);
    let tab = StorybookVisual.render_preset(DARK_THEME, PAGE, TAB_BEHAVIOR_PRESET, 0);
    let vertical_bar =
        StorybookVisual.render_preset(DARK_THEME, PAGE, VERTICAL_SCROLLBAR_PRESET, 0);
    let horizontal_bar =
        StorybookVisual.render_preset(DARK_THEME, PAGE, HORIZONTAL_SCROLLBAR_PRESET, 0);
    let leading_slot = StorybookVisual.render_preset(DARK_THEME, PAGE, LEADING_SLOT_PRESET, 0);
    let trailing_buttons =
        StorybookVisual.render_preset(DARK_THEME, PAGE, TRAILING_BUTTONS_PRESET, 0);
    let clear_action = StorybookVisual.render_preset(DARK_THEME, PAGE, CLEAR_ACTION_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &chat, &newline) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &newline, &wrap) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &wrap, &resize) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &resize, &auto_grow) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &auto_grow, &vertical) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &vertical, &horizontal) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &horizontal, &tab) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &tab, &vertical_bar) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &vertical_bar, &horizontal_bar) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &horizontal_bar, &leading_slot) > BODY_DIFF_THRESHOLD);
    assert!(
        component_body_pixel_diff(PAGE, &leading_slot, &trailing_buttons) > BODY_DIFF_THRESHOLD
    );
    assert!(
        component_body_pixel_diff(PAGE, &trailing_buttons, &clear_action) > BODY_DIFF_THRESHOLD
    );
}

#[test]
fn text_area_setting_option_updates_multiline_style() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn text_area_preview_action_updates_multiline_state() {
    assert_clicked_page_changes_body(PAGE);
}

pub(super) fn inspector_setting_rows() -> Result<Vec<String>, String> {
    let examples = crate::StoryCatalog.examples();
    let example = examples
        .iter()
        .find(|it| it.page == PAGE)
        .ok_or_else(|| "text-area story example".to_string())?;
    let screen_state = StorybookScreenState::default();
    let scenario = ScenarioContext {
        selected_page: PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: CHAT_PRESET,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        screen_state: &screen_state,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
    };

    Ok(inspector_rows::settings_rows(
        example.tree.root(),
        example,
        scenario,
    ))
}
