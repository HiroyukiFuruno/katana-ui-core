use super::*;

#[test]
fn preset_tab_updates_selected_preview_body() {
    let before = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, DEFAULT_PRESET, 0);
    let after = StorybookVisual.render_preset(DARK_THEME, BUTTON_PAGE, INTERACTIVE_PRESET, 0);

    assert!(
        component_body_pixel_diff(BUTTON_PAGE, &before, &after) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn text_button_presets_render_distinct_text_button_bodies() {
    assert_button_family_presets_render_distinct(TEXT_BUTTON_PAGE);
}

#[test]
fn svg_button_presets_render_distinct_svg_button_bodies() {
    assert_button_family_presets_render_distinct(SVG_BUTTON_PAGE);
}

#[test]
fn settings_update_selected_preview_body() {
    let mut state = button_state();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let setting = control_rect(StorybookButtonOptionControl::Disabled);

    assert!(apply_click(&mut state, setting.x + 1, setting.y + 1));
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(
        component_body_pixel_diff(BUTTON_PAGE, &before, &after) > COMPONENT_BODY_DIFF_THRESHOLD
    );
}

#[test]
fn hovering_button_preview_updates_surface_without_click_action() {
    let mut state = button_state();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let rect = preview_detail::button_action_hit_rect(BUTTON_PAGE);

    assert!(super::super::window_interaction::apply_hover_at(
        &mut state,
        rect.x + rect.width / 2,
        rect.y + rect.height / 2
    ));
    assert_eq!(0, state.screen_state.action_count);
    assert!(state.screen_state.preview_hovered);

    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(component_body_pixel_diff(BUTTON_PAGE, &before, &after) > BUTTON_HOVER_DIFF_THRESHOLD);
}

#[test]
fn button_preset_tab_updates_summary_setting_value() {
    let modern = preview::summary_full_samples_for_test(button_summary_scenario(DEFAULT_PRESET));
    let classic =
        preview::summary_full_samples_for_test(button_summary_scenario(INTERACTIVE_PRESET));
    let basic = preview::summary_full_samples_for_test(button_summary_scenario(EDGE_PRESET));

    assert_eq!("setting layout=modern", modern[SUMMARY_SETTING_INDEX]);
    assert_eq!("setting layout=classic", classic[SUMMARY_SETTING_INDEX]);
    assert_eq!("setting layout=basic", basic[SUMMARY_SETTING_INDEX]);
    assert_ne!(
        modern[SUMMARY_SETTING_INDEX],
        classic[SUMMARY_SETTING_INDEX]
    );
    assert_ne!(classic[SUMMARY_SETTING_INDEX], basic[SUMMARY_SETTING_INDEX]);
}

#[test]
fn button_preset_tab_updates_inspector_effective_setting_values() {
    let modern = button_options_draw::effective_setting_value_for_test(
        button_summary_scenario(DEFAULT_PRESET),
        StorybookButtonOptionControl::Height,
    );
    let classic = button_options_draw::effective_setting_value_for_test(
        button_summary_scenario(INTERACTIVE_PRESET),
        StorybookButtonOptionControl::Height,
    );
    let basic = button_options_draw::effective_setting_value_for_test(
        button_summary_scenario(EDGE_PRESET),
        StorybookButtonOptionControl::Height,
    );

    assert_eq!("auto 40px", modern);
    assert_eq!("auto 38px", classic);
    assert_eq!("auto 34px", basic);
}

pub(super) fn assert_button_family_presets_render_distinct(page: &str) {
    let default = StorybookVisual.render_preset(DARK_THEME, page, DEFAULT_PRESET, 0);
    let interactive = StorybookVisual.render_preset(DARK_THEME, page, INTERACTIVE_PRESET, 0);
    let edge = StorybookVisual.render_preset(DARK_THEME, page, EDGE_PRESET, 0);

    assert!(
        component_body_pixel_diff(page, &default, &interactive) > COMPONENT_BODY_DIFF_THRESHOLD
    );
    assert!(component_body_pixel_diff(page, &interactive, &edge) > COMPONENT_BODY_DIFF_THRESHOLD);
}

pub(super) fn button_summary_scenario(preset_index: usize) -> ScenarioContext<'static> {
    button_summary_scenario_with_state(
        preset_index,
        super::super::screen_state::StorybookScreenState::default(),
    )
}

pub(super) fn button_summary_scenario_with_state(
    preset_index: usize,
    screen_state: super::super::screen_state::StorybookScreenState,
) -> ScenarioContext<'static> {
    let screen_state = Box::leak(Box::new(screen_state));
    ScenarioContext {
        selected_page: BUTTON_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state,
    }
}

pub(super) fn button_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: BUTTON_PAGE,
        ..StorybookWindowState::default()
    }
}
