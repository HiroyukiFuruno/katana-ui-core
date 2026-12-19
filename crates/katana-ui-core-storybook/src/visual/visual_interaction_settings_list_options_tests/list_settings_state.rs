use super::*;

#[test]
fn settings_list_inspector_options_mutate_field_control_and_reset_semantic_state()
-> Result<(), String> {
    for &(setting, expected_state) in EXPECTED_STATES {
        let mut state = page_state();
        let before = render_state(&state);
        click_option(&mut state, setting)?;
        let after = render_state(&state);

        assert_eq!(setting, state.screen_state.last_setting);
        assert_eq!(expected_state, state.screen_state.state_label);
        assert_settings_list_runtime(setting, &state);
        assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
    }
    Ok(())
}

#[test]
fn settings_list_window_interaction_keeps_query_field_collapse_and_reset_instance_isolated()
-> Result<(), String> {
    let mut state = page_state();
    configure_primary_instance(&mut state)?;
    let primary = state.screen_state.clone();

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!(0, state.screen_state.action_count);
    assert_eq!("idle", state.screen_state.state_label);
    assert!(!state.screen_state.live.settings_list.has_query_filter());
    assert!(
        !state
            .screen_state
            .live
            .settings_list
            .has_collapsed_chat_section()
    );
    assert!(!state.screen_state.live.settings_list.has_dirty_font_size());

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary, state.screen_state);
    Ok(())
}

pub(super) fn configure_primary_instance(state: &mut StorybookWindowState) -> Result<(), String> {
    state.select_instance(PRIMARY_INSTANCE);
    let before = render_state(state);
    click_component(state);
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!(
        "settings_filter_update_collapse",
        state.screen_state.last_action
    );
    assert_eq!("settings_field_changed", state.screen_state.last_event);
    assert_eq!("dirty=font-size", state.screen_state.state_label);
    assert!(state.screen_state.live.settings_list.has_dirty_font_size());
    assert_eq!(
        "settings_update_field",
        state.screen_state.live.settings_list.callback_action()
    );
    click_option(state, "settings_list.query")?;
    assert!(state.screen_state.live.settings_list.has_query_filter());
    click_option(state, "settings_list.default_collapsed")?;
    assert!(
        state
            .screen_state
            .live
            .settings_list
            .has_collapsed_chat_section()
    );
    click_option(state, "settings_list.reset")?;
    assert!(!state.screen_state.live.settings_list.has_dirty_font_size());
    assert_eq!(
        "settings_reset_field",
        state.screen_state.live.settings_list.callback_action()
    );
    assert!(component_body_pixel_diff(PAGE, &before, &render_state(state)) > 0);
    Ok(())
}

pub(super) fn assert_settings_list_runtime(setting: &str, state: &StorybookWindowState) {
    let settings_list = &state.screen_state.live.settings_list;
    let options = settings_list.option_state();
    match setting {
        "settings_list.label" => assert!(options.label_workspace),
        "settings_list.density" => assert!(options.density_compact),
        "settings_list.dirty_visualization" => assert!(options.dirty_highlight),
        "settings_list.query" => assert!(settings_list.has_query_filter()),
        "settings_list.sections" => assert!(options.sections_app_lint),
        "settings_list.section_label" => assert!(options.section_label_editor),
        "settings_list.section_description" => assert!(options.section_description_visible),
        "settings_list.section_icon" => assert!(options.section_icon_gear),
        "settings_list.field_count" => assert_eq!(5, options.field_count),
        "settings_list.section_footer" => assert!(options.section_footer_policy),
        "settings_list.section_collapsible" => assert!(options.section_collapsible),
        "settings_list.default_collapsed" => {
            assert!(options.default_collapsed);
            assert!(settings_list.has_collapsed_chat_section());
        }
        "settings_list.field_label" => assert!(options.field_label_font_size),
        "settings_list.field_description" => assert!(options.field_description_visible),
        "settings_list.control_kind" => assert!(options.control_kind_number),
        "settings_list.control_options" => assert_eq!(4, options.control_option_count),
        "settings_list.custom_control" => assert!(options.custom_control_button),
        "settings_list.set_value" => {
            assert!(options.value_changed);
            assert!(settings_list.has_dirty_font_size());
        }
        "settings_list.reset" => {
            assert!(options.reset_default);
            assert!(!settings_list.has_dirty_font_size());
        }
        _ => {}
    }
}

pub(super) fn click_option(state: &mut StorybookWindowState, setting: &str) -> Result<(), String> {
    let index = option_index(setting)?;
    let row = layout_metrics::inspector_setting_row_hit_rect(index);

    assert!(apply_click(state, row.x + 1, row.y + 1));
    Ok(())
}

pub(super) fn click_component(state: &mut StorybookWindowState) {
    let rect = preview_detail::component_action_hit_rect(PAGE);

    assert!(apply_click(state, rect.x + 1, rect.y + 1));
}

pub(super) fn option_index(setting: &str) -> Result<usize, String> {
    storybook_ui_option_contract::options_for_page(PAGE)
        .iter()
        .position(|option| option.setting == setting)
        .ok_or_else(|| format!("missing settings-list option `{setting}`"))
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn page_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    }
}
