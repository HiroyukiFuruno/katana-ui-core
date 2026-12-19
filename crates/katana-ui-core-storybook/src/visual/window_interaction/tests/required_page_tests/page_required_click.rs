use super::*;

#[test]
fn every_required_page_has_screen_action_and_settings_paths() {
    for page in StoryRequirements::required_pages() {
        assert_required_page_has_screen_action_and_setting_path(page);
    }
}

#[test]
fn every_required_page_keeps_settings_state_separate_from_other_pages() {
    for &page in StoryRequirements::required_pages() {
        assert_required_page_keeps_settings_state_separate_from(other_page_for(page), page);
    }
}

#[test]
fn every_required_page_click_repaints_component_body() {
    for &page in StoryRequirements::required_pages() {
        assert_preview_click_repaints_component_body(page);
    }
}

#[test]
fn every_required_page_setting_repaints_component_body() {
    for &page in StoryRequirements::required_pages() {
        assert_setting_click_repaints_component_body(page);
    }
}

pub(super) fn assert_required_page_has_screen_action_and_setting_path(page: &'static str) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let target = preview_detail::component_action_hit_rect(page);

    assert!(target.width > 0, "{page} lacks preview action target");
    assert!(
        click_rect(&mut state, target),
        "{page} preview action did not mutate state"
    );
    assert_eq!(1, state.screen_state.action_count, "{page} action count");
    let spec = StorybookInteractionSpec::for_page(page);
    assert_eq!(spec.action, state.screen_state.last_action, "{page} action");
    assert_eq!(spec.event, state.screen_state.last_event, "{page} event");
    assert_eq!(spec.state, state.screen_state.state_label, "{page} state");

    let setting = setting_target_for_page(page);
    assert!(
        click_rect(&mut state, setting),
        "{page} setting click did not mutate state"
    );
    assert_settings_result(page, spec, state);
}

pub(super) fn assert_required_page_keeps_settings_state_separate_from(
    other_page: &'static str,
    page: &'static str,
) {
    let mut state = StorybookWindowState::default();
    let spec = StorybookInteractionSpec::for_page(page);

    state.select_page(page);
    assert_setting_click(&mut state, page);
    assert_settings_result(page, spec, state.clone());

    state.select_page(other_page);
    assert_eq!(
        0, state.screen_state.settings_revision,
        "{page} leaked setting revision"
    );
    assert_eq!(
        "none", state.screen_state.last_setting,
        "{page} leaked setting"
    );

    state.select_page(page);
    assert_settings_result(page, spec, state);
}

pub(super) fn assert_preview_click_repaints_component_body(page: &'static str) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let before = render_state(&state);

    assert_preview_click(&mut state, page);

    let after = render_state(&state);
    assert!(
        component_body_pixel_diff(page, &before, &after) > COMPONENT_BODY_REPAINT_THRESHOLD,
        "{page} preview action did not repaint component body"
    );
}

pub(super) fn assert_setting_click_repaints_component_body(page: &'static str) {
    let mut state = StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    };
    let before = render_state(&state);
    let setting = repaint_setting_target_for_page(page);

    assert!(
        click_rect(&mut state, setting),
        "{page} setting click did not mutate state"
    );

    let after = render_state(&state);
    assert!(
        component_body_pixel_diff(page, &before, &after) > COMPONENT_BODY_REPAINT_THRESHOLD,
        "{page} setting did not repaint component body"
    );
}

pub(super) fn assert_preview_click(state: &mut StorybookWindowState, page: &'static str) {
    let target = preview_detail::component_action_hit_rect(page);

    assert!(target.width > 0, "{page} lacks preview action target");
    assert!(
        click_rect(state, target),
        "{page} preview action did not mutate state"
    );
}

pub(super) fn assert_setting_click(state: &mut StorybookWindowState, page: &'static str) {
    let setting = setting_target_for_page(page);

    assert!(
        click_rect(state, setting),
        "{page} setting click did not mutate state"
    );
}

pub(super) fn click_rect(
    state: &mut StorybookWindowState,
    rect: layout_metrics::LayoutRect,
) -> bool {
    apply_click(
        state,
        rect.x + CLICK_POINT_OFFSET,
        rect.y + CLICK_POINT_OFFSET,
    )
}

pub(super) fn setting_target_for_page(page: &str) -> layout_metrics::LayoutRect {
    if is_button_page(page) {
        return control_rect(StorybookButtonOptionControl::Label);
    }
    layout_metrics::button_setting_hit_rect()
}

pub(super) fn repaint_setting_target_for_page(page: &str) -> layout_metrics::LayoutRect {
    if is_button_page(page) {
        return control_rect(StorybookButtonOptionControl::Border);
    }
    layout_metrics::button_setting_hit_rect()
}
