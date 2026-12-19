use super::*;

#[test]
fn menu_disabled_item_click_does_not_select_or_callback() {
    let mut state = menu_state(DISABLED_PRESET);
    state.screen_state.selection.select_open = true;
    let component = preview_detail::component_action_hit_rect(PAGE);
    let disabled = dedicated_dod_molecule_menu::second_row_rect(component);

    assert!(apply_click(&mut state, disabled.x + 1, disabled.y + 1));
    assert_eq!(0, state.screen_state.action_count);
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!("none", state.screen_state.last_event);
    assert_eq!(None, state.screen_state.selection.select_selected_index);
}

#[test]
fn menu_click_actions_change_rendered_component_body() {
    let mut state = menu_state(MENU_ITEMS_PRESET);
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let component = preview_detail::component_action_hit_rect(PAGE);
    let open = dedicated_dod_molecule_menu::first_row_rect(component);

    assert!(apply_click(&mut state, open.x + 1, open.y + 1));
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

#[test]
fn menu_window_interaction_keeps_open_select_shortcut_instance_isolated() {
    let mut state = menu_state(MENU_ITEMS_PRESET);

    state.select_instance(PRIMARY_INSTANCE);
    click_first_row(&mut state);
    click_second_row(&mut state);
    let primary = state.screen_state.clone();
    let primary_canvas = render_state(&state);
    assert_eq!("menu_select", primary.last_action);
    assert_eq!(Some(1), primary.selection.select_selected_index);

    state.select_instance(SECONDARY_INSTANCE);
    assert_eq!("none", state.screen_state.last_action);
    click_first_row(&mut state);
    let secondary = state.screen_state.clone();
    let secondary_canvas = render_state(&state);
    assert_eq!("menu_open", secondary.last_action);
    assert!(secondary.selection.select_open);
    assert_eq!(None, secondary.selection.select_selected_index);

    state.select_instance(PRIMARY_INSTANCE);
    assert_eq!(primary.last_action, state.screen_state.last_action);
    assert_eq!(
        primary.selection.select_selected_index,
        state.screen_state.selection.select_selected_index
    );
    assert!(
        component_body_pixel_diff(PAGE, &primary_canvas, &secondary_canvas) > BODY_DIFF_THRESHOLD
    );
}

#[test]
fn menu_light_and_dark_row_uses_theme_surface() {
    assert_row_token(DARK_THEME, ThemeSnapshot::dark());
    assert_row_token(LIGHT_THEME, ThemeSnapshot::light());
}

pub(super) fn click_second_row(state: &mut StorybookWindowState) {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let row = dedicated_dod_molecule_menu::second_row_rect(component);

    assert!(apply_click(state, row.x + 1, row.y + 1));
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn assert_row_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, MENU_ITEMS_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + ROW_X + ROW_SAMPLE_OFFSET,
            component.y + FIRST_ROW_Y + ROW_SAMPLE_OFFSET
        )
    );
}
