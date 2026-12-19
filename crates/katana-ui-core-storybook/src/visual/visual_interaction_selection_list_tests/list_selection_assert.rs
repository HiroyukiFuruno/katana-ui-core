use super::*;

#[test]
fn selection_list_exposes_leaf_presets_options_and_selection_contract() {
    let presets = StoryPresetLabels::for_page(PAGE);
    let options = storybook_ui_option_contract::options_for_page(PAGE);
    let rows = storybook_ui_option_contract::settings_rows_for(PAGE);
    let spec = StorybookInteractionSpec::for_page(PAGE);

    assert!(presets.len() >= REQUIRED_PRESET_COUNT);
    assert!(options.len() >= REQUIRED_OPTION_COUNT);
    assert_eq!(options.len(), rows.len());
    assert_eq!("selection_list_select_row", spec.action);
    assert_eq!("select_box_selected", spec.event);
    assert_eq!("interaction.selected_index", spec.option);
    assert_eq!("2", spec.after);
    assert_eq!("single=2 multi=none focus=2", spec.state);
    assert!(
        options
            .iter()
            .any(|option| option.setting == "selection_list.marker")
    );
    assert!(
        options
            .iter()
            .any(|option| option.setting == "selection_list.more_row")
    );
    assert!(
        !options
            .iter()
            .any(|option| option.setting == "theme.marker")
    );
}

#[test]
fn selection_list_presets_render_distinct_list_bodies() {
    let items = StorybookVisual.render_preset(DARK_THEME, PAGE, ITEMS_PRESET, 0);
    let selected = StorybookVisual.render_preset(DARK_THEME, PAGE, SELECT_PRESET, 0);
    let multi = StorybookVisual.render_preset(DARK_THEME, PAGE, MULTI_PRESET, 0);
    let themed = StorybookVisual.render_preset(DARK_THEME, PAGE, THEME_PRESET, 0);

    assert!(component_body_pixel_diff(PAGE, &items, &selected) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &selected, &multi) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &items, &themed) > BODY_DIFF_THRESHOLD);
}

#[test]
fn selection_list_setting_option_updates_list_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn selection_list_preview_action_updates_list_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn selection_list_live_hover_focus_keyboard_and_scroll_use_core_paths() {
    let mut state = page_state();
    let target = preview_detail::component_action_hit_rect(PAGE);
    assert_selection_list_hover(&mut state, target);
    assert_selection_list_focus(&mut state, target);
    assert_selection_list_keyboard(&mut state);
    assert_selection_list_scroll(&mut state, target);
}

pub(super) fn assert_selection_list_hover(
    state: &mut StorybookWindowState,
    target: super::super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(apply_hover_at(state, target.x + 1, target.y + 1));
    let after = render_state(state);
    assert_eq!("selection_list_hover", state.screen_state.last_action);
    assert_eq!("hover_start", state.screen_state.last_event);
    assert_eq!("hover=true", state.screen_state.state_label);
    assert!(state.screen_state.selection.selection_list_hovered);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_selection_list_focus(
    state: &mut StorybookWindowState,
    target: super::super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(focus_clickable_at_for_audit(
        state,
        target.x + 1,
        target.y + 1
    ));
    let after = render_state(state);

    assert_eq!("selection_list_focus", state.screen_state.last_action);
    assert_eq!("focus", state.screen_state.last_event);
    assert_eq!(
        "single=none multi=none focus=0",
        state.screen_state.state_label
    );
    assert!(state.screen_state.is_button_focused());
    assert_eq!(
        Some(0),
        state.screen_state.selection.selection_list_focus_index
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_selection_list_keyboard(state: &mut StorybookWindowState) {
    let before = render_state(state);
    assert!(apply_clickable_keyboard_activation_for_audit(state));
    let after = render_state(state);

    assert_eq!(
        "selection_list_keyboard_next",
        state.screen_state.last_action
    );
    assert_eq!("set_selected_index", state.screen_state.last_event);
    assert_eq!(
        "single=1 multi=none focus=1",
        state.screen_state.state_label
    );
    assert_eq!(
        Some(1),
        state.screen_state.selection.selection_list_focus_index
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn assert_selection_list_scroll(
    state: &mut StorybookWindowState,
    target: super::super::layout_metrics::LayoutRect,
) {
    let before = render_state(state);
    assert!(apply_selection_list_scroll_for_audit(
        state,
        target.x + 1,
        target.y + 1
    ));
    let after = render_state(state);

    assert_eq!("selection_list_scroll", state.screen_state.last_action);
    assert_eq!("scroll_by", state.screen_state.last_event);
    assert_eq!("scroll=1", state.screen_state.state_label);
    assert_eq!(1, state.screen_state.selection.selection_list_scroll_offset);
    assert!(component_body_pixel_diff(PAGE, &before, &after) > 0);
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    super::super::render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state.clone(),
    )
}
