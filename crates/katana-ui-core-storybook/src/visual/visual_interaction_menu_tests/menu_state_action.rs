use super::*;

#[test]
fn menu_exposes_leaf_presets_options_and_menu_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("menu_open", spec.action);
    assert_eq!("menu_opened", spec.event);
    assert_eq!("interaction.open", spec.option);
    assert_eq!("true", spec.after);
    assert_eq!("open=true", spec.state);
    assert!(
        options
            .iter()
            .any(|option| option.setting == "menu.panel_placement")
    );
    assert!(!options.iter().any(|option| option.setting == "overflow"));
    assert!(
        !options
            .iter()
            .any(|option| option.setting.contains("submenu"))
    );
    assert!(
        !options
            .iter()
            .any(|option| option.setting.contains("separator"))
    );
}

#[test]
fn menu_presets_render_distinct_menu_bodies() {
    let items = StorybookVisual.render_preset(DARK_THEME, PAGE, MENU_ITEMS_PRESET, 0);
    let shortcut = StorybookVisual.render_preset(DARK_THEME, PAGE, SHORTCUT_PRESET, 0);
    let disabled = StorybookVisual.render_preset(DARK_THEME, PAGE, DISABLED_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &items, &shortcut) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &shortcut, &disabled) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &items, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn menu_setting_option_updates_menu_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn menu_preview_action_updates_menu_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn menu_story_connects_action_event_and_callback_contract() {
    let examples = StoryCatalog.examples();
    let story = examples.iter().find(|example| example.page == PAGE);

    assert!(story.is_some(), "menu story exists");
    let Some(story) = story else {
        return;
    };

    let actions: Vec<&str> = story
        .callback_logs
        .iter()
        .map(|callback| callback.action.as_str())
        .collect();

    assert!(actions.contains(&"menu_open"));
    assert!(actions.contains(&"menu_close"));
    assert!(actions.contains(&"menu_select"));
    assert!(actions.contains(&"menu_shortcut_activate"));
    assert!(!actions.contains(&"menu_disabled"));
}

#[test]
fn menu_open_close_clicks_update_action_event_state() {
    let mut state = menu_state(MENU_ITEMS_PRESET);
    let component = preview_detail::component_action_hit_rect(PAGE);
    let open = dedicated_dod_molecule_menu::first_row_rect(component);
    let close = dedicated_dod_molecule_menu::second_row_rect(component);

    assert!(apply_click(&mut state, open.x + 1, open.y + 1));
    assert_eq!(1, state.screen_state.action_count);
    assert!(state.screen_state.selection.select_open);
    assert_eq!("menu_open", state.screen_state.last_action);
    assert_eq!("menu_opened", state.screen_state.last_event);

    assert!(apply_click(&mut state, close.x + 1, close.y + 1));
    assert_eq!(2, state.screen_state.action_count);
    assert!(!state.screen_state.selection.select_open);
    assert_eq!("menu_select", state.screen_state.last_action);
    assert_eq!("menu_item_selected", state.screen_state.last_event);
    assert_eq!(Some(1), state.screen_state.selection.select_selected_index);
}

#[test]
fn menu_shortcut_activation_uses_action_path_callback() {
    let mut state = menu_state(SHORTCUT_PRESET);
    let component = preview_detail::component_action_hit_rect(PAGE);
    let shortcut = dedicated_dod_molecule_menu::first_row_rect(component);

    assert!(apply_click(&mut state, shortcut.x + 1, shortcut.y + 1));
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!("menu_shortcut_activate", state.screen_state.last_action);
    assert_eq!("menu_item_selected", state.screen_state.last_event);
    assert_eq!(
        "shortcut=Cmd+O selected=open",
        state.screen_state.state_label
    );
    assert_eq!(Some(0), state.screen_state.selection.select_selected_index);
}

#[test]
fn menu_shortcut_activation_keeps_instance_state_isolated() {
    let mut state = menu_state(SHORTCUT_PRESET);

    state.select_instance(PRIMARY_INSTANCE);
    click_first_row(&mut state);
    let primary = state.screen_state.clone();
    assert_eq!("menu_shortcut_activate", primary.last_action);
    assert_eq!(Some(0), primary.selection.select_selected_index);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!(None, state.screen_state.selection.select_selected_index);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(
        primary.selection.select_selected_index,
        state.screen_state.selection.select_selected_index
    );
}

pub(super) fn menu_state(preset_index: usize) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: PAGE,
        preset_index,
        ..StorybookWindowState::default()
    }
}

pub(super) fn click_first_row(state: &mut StorybookWindowState) {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let row = dedicated_dod_molecule_menu::first_row_rect(component);

    assert!(apply_click(state, row.x + 1, row.y + 1));
}
