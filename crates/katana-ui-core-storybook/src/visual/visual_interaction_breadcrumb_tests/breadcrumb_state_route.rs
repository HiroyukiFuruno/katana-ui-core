use super::*;

#[test]
fn breadcrumb_exposes_leaf_presets_options_and_route_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("breadcrumb_click", spec.action);
    assert_eq!("route_changed", spec.event);
    assert_eq!("interaction.selected_index", spec.option);
    assert_eq!("2", spec.after);
    assert_eq!("route=2", spec.state);
    assert!(
        options
            .iter()
            .any(|option| option.setting == "breadcrumb.crumb_action")
    );
}

#[test]
fn breadcrumb_presets_render_distinct_trail_click_overflow_and_theme_states() {
    let trail = StorybookVisual.render_preset(DARK_THEME, PAGE, TRAIL_PRESET, 0);
    let click = StorybookVisual.render_preset(DARK_THEME, PAGE, CLICK_PRESET, 0);
    let overflow = StorybookVisual.render_preset(DARK_THEME, PAGE, OVERFLOW_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &trail, &click) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &click, &overflow) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &trail, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn breadcrumb_setting_option_updates_route_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn breadcrumb_preview_action_updates_route_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn breadcrumb_clicking_each_crumb_updates_action_event_and_route_state() -> Result<(), String> {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let root = dedicated_breadcrumb::root_crumb_rect(component.x, component.y);
    let src = dedicated_breadcrumb::src_crumb_rect(component.x, component.y);
    let file = dedicated_breadcrumb::file_crumb_rect(component.x, component.y);

    assert_crumb_click_updates_state(ROOT_INDEX, &root, "0", "route=0")?;
    assert_crumb_click_updates_state(SRC_INDEX, &src, "1", "route=1")?;
    assert_crumb_click_updates_state(FILE_INDEX, &file, "2", "route=2")?;

    Ok(())
}

#[test]
fn breadcrumb_hover_focus_and_keyboard_route_through_core_action_state() {
    assert_breadcrumb_hover_updates_state();
    assert_breadcrumb_focus_updates_state();
    assert_breadcrumb_keyboard_after_focus_updates_state();
}

pub(super) fn assert_breadcrumb_keyboard_after_focus_updates_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let target = breadcrumb_file_target();
    assert!(focus_clickable_at_for_audit(
        &mut state,
        target.x + 1,
        target.y + 1
    ));
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(apply_clickable_keyboard_activation_for_audit(&mut state));

    assert_eq!("breadcrumb_click", state.screen_state.last_action);
    assert_eq!("route_changed", state.screen_state.last_event);
    assert_eq!(
        "interaction.selected_index",
        state.screen_state.last_setting
    );
    assert_eq!("1", state.screen_state.last_setting_value);
    assert_eq!("route=1", state.screen_state.state_label);
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

pub(super) fn breadcrumb_file_target() -> crate::visual::layout_metrics::LayoutRect {
    let component = preview_detail::component_action_hit_rect(PAGE);
    dedicated_breadcrumb::file_crumb_rect(component.x, component.y)
}

pub(super) fn assert_crumb_click_updates_state(
    index: usize,
    rect: &crate::visual::layout_metrics::LayoutRect,
    route_value: &str,
    route_state: &str,
) -> Result<(), String> {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let clicked = apply_click(&mut state, rect.x + 1, rect.y + 1);
    assert!(
        clicked,
        "breadcrumb crumb {index} click should mutate state"
    );
    assert_eq!(
        "breadcrumb_click", state.screen_state.last_action,
        "index {index} action"
    );
    assert_eq!(
        "route_changed", state.screen_state.last_event,
        "index {index} event"
    );
    assert_eq!(
        "interaction.selected_index", state.screen_state.last_setting,
        "index {index} setting"
    );
    assert_eq!(
        route_value, state.screen_state.last_setting_value,
        "index {index} setting value"
    );
    assert_eq!(
        route_state, state.screen_state.state_label,
        "index {index} state"
    );
    assert_eq!(
        index, state.screen_state.breadcrumb_selected_index,
        "index {index} selected index"
    );
    Ok(())
}

#[test]
fn breadcrumb_light_and_dark_bar_uses_theme_surface() {
    assert_bar_token(DARK_THEME, ThemeSnapshot::dark());
    assert_bar_token(LIGHT_THEME, ThemeSnapshot::light());
}
