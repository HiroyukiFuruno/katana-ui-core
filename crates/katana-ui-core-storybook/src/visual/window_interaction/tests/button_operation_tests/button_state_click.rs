use super::*;

#[test]
fn click_button_operation_updates_action_event_state_for_button_preview() {
    let mut state = button_state();
    let button = preview_detail::button_action_hit_rect("button");

    assert_eq!(
        Some(StorybookButtonOperation::PreviewButton),
        button_operation_at(&state, button.x + 1, button.y + 1)
    );
    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!("button_press", state.screen_state.last_action);
    assert_eq!("button_clicked", state.screen_state.last_event);
    assert_eq!("pressed=true", state.screen_state.state_label);
}

#[test]
fn repeated_button_click_returns_to_released_state_then_presses_again() {
    let mut state = button_state();
    let button = preview_detail::button_action_hit_rect("button");

    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!(1, state.screen_state.action_count);
    assert_eq!("pressed=true", state.screen_state.state_label);

    assert!(state.screen_state.release_button_press());
    assert_eq!("pressed=false", state.screen_state.state_label);

    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!(2, state.screen_state.action_count);
    assert_eq!("pressed=true", state.screen_state.state_label);
}

#[test]
fn preset_tabs_do_not_share_button_press_state() {
    let mut state = button_state();
    let button = preview_detail::button_action_hit_rect("button");
    let classic = layout_metrics::preset_tab_rect(layout_metrics::PRESET_INTERACTIVE_INDEX);

    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!("pressed=true", state.screen_state.state_label);
    assert!(apply_click(&mut state, classic.x + 1, classic.y + 1));

    assert_eq!(layout_metrics::PRESET_INTERACTIVE_INDEX, state.preset_index);
    assert_eq!("idle", state.screen_state.state_label);
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!(0, state.screen_state.action_count);

    let modern = layout_metrics::preset_tab_rect(0);
    assert!(apply_click(&mut state, modern.x + 1, modern.y + 1));
    assert_eq!(0, state.preset_index);
    assert_eq!("pressed=true", state.screen_state.state_label);
    assert_eq!("button_press", state.screen_state.last_action);
}

#[test]
fn button_and_text_button_do_not_share_button_press_state() {
    let mut state = button_state();
    let button = preview_detail::button_action_hit_rect("button");

    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!("pressed=true", state.screen_state.state_label);
    click_page(&mut state, TEXT_BUTTON_PAGE);

    assert_eq!(TEXT_BUTTON_PAGE, state.selected_page);
    assert_eq!("idle", state.screen_state.state_label);
    assert_eq!("none", state.screen_state.last_action);
    assert_eq!(0, state.screen_state.action_count);

    let text_button = preview_detail::button_action_hit_rect(TEXT_BUTTON_PAGE);
    assert!(apply_click(
        &mut state,
        text_button.x + 1,
        text_button.y + 1
    ));
    assert_eq!("text_button_press", state.screen_state.last_action);

    click_page(&mut state, "button");
    assert_eq!("button", state.selected_page);
    assert_eq!("button_press", state.screen_state.last_action);

    click_page(&mut state, TEXT_BUTTON_PAGE);
    assert_eq!("text_button_press", state.screen_state.last_action);
}

#[test]
fn click_button_option_operation_updates_action_event_state_option_and_rendering() {
    let mut state = button_state();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let setting = control_rect(StorybookButtonOptionControl::Label);

    assert_eq!(
        Some(StorybookButtonOperation::ButtonOption(
            StorybookButtonOptionControl::Label
        )),
        button_operation_at(&state, setting.x + 1, setting.y + 1)
    );
    assert!(apply_click(&mut state, setting.x + 1, setting.y + 1));
    assert_eq!("button_option_apply", state.screen_state.last_action);
    assert_eq!("button_option_changed", state.screen_state.last_event);
    assert_eq!("label=ja", state.screen_state.state_label);
    assert_eq!("label", state.screen_state.last_setting);
    assert_eq!("保存する", state.screen_state.last_setting_value);
    assert!(state.screen_state.has_settings_override());

    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(pixel_diff(&before, &after) > UI_INTERACTION_DIFF_THRESHOLD);
}

#[test]
fn click_button_option_control_updates_action_event_state_option_and_rendering() {
    for control in StorybookButtonOptionControl::all() {
        assert_button_option_control_updates_action_event_state_option_and_rendering(control);
    }
}

#[test]
fn click_button_option_disabled_state_blocks_action_event_for_button_preview() {
    let mut state = button_state();
    let control = control_rect(StorybookButtonOptionControl::Disabled);
    let button = preview_detail::button_action_hit_rect("button");

    assert!(apply_click(&mut state, control.x + 1, control.y + 1));
    assert!(apply_click(&mut state, button.x + 1, button.y + 1));
    assert_eq!(0, state.screen_state.action_count);
    assert_eq!("button_press_blocked", state.screen_state.last_action);
    assert_eq!("button_disabled_ignored", state.screen_state.last_event);
    assert_eq!("disabled=true", state.screen_state.state_label);
}

pub(super) fn pixel_diff(before: &crate::visual::Canvas, after: &crate::visual::Canvas) -> usize {
    before
        .pixels()
        .iter()
        .zip(after.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}

pub(super) fn button_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: "button",
        ..StorybookWindowState::default()
    }
}
