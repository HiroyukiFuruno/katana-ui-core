use super::*;

#[test]
fn every_required_page_keeps_action_state_separate_from_other_pages() {
    for &page in StoryRequirements::required_pages() {
        assert_required_page_keeps_action_state_separate_from(other_page_for(page), page);
    }
}

#[test]
fn every_required_page_keeps_window_interaction_instances_separate() {
    for &page in StoryRequirements::required_pages() {
        assert_required_page_keeps_window_interaction_instances_separate(page);
    }
}

#[test]
fn every_required_page_preset_tab_repaints_component_body() {
    for &page in StoryRequirements::required_pages() {
        assert_preset_tabs_repaint_component_body(page);
    }
}

#[test]
fn every_required_page_keeps_action_and_settings_state_separate_between_presets() {
    for &page in StoryRequirements::required_pages() {
        if StoryPresetLabels::for_page(page).len() <= SECOND_PRESET_INDEX {
            continue;
        }
        assert_required_page_keeps_action_and_settings_state_separate_between_presets(page);
    }
}

pub(super) fn assert_required_page_keeps_action_state_separate_from(
    other_page: &'static str,
    page: &'static str,
) {
    let mut state = StorybookWindowState::default();
    let spec = StorybookInteractionSpec::for_page(page);

    state.select_page(page);
    assert_preview_click(&mut state, page);
    assert_eq!(spec.action, state.screen_state.last_action, "{page} action");

    state.select_page(other_page);
    assert_eq!(
        "idle", state.screen_state.state_label,
        "{page} leaked state"
    );
    assert_eq!(
        "none", state.screen_state.last_action,
        "{page} leaked action"
    );
    assert_eq!(0, state.screen_state.action_count, "{page} leaked count");

    state.select_page(page);
    assert_eq!(
        spec.action, state.screen_state.last_action,
        "{page} lost action"
    );
    assert_eq!(
        spec.event, state.screen_state.last_event,
        "{page} lost event"
    );
    assert_eq!(1, state.screen_state.action_count, "{page} lost count");
}

pub(super) fn assert_required_page_keeps_action_and_settings_state_separate_between_presets(
    page: &'static str,
) {
    let mut state = StorybookWindowState::default();

    state.select_page(page);
    let original_preset_index = state.preset_index;
    assert_preview_click(&mut state, page);
    let action_screen_state = state.screen_state.clone();
    assert_setting_click(&mut state, page);
    let stored_preset_index = state.preset_index;
    let expected_action_count = if stored_preset_index == original_preset_index {
        1
    } else {
        0
    };
    assert_eq!(
        expected_action_count, state.screen_state.action_count,
        "{page} action"
    );
    assert_eq!(1, state.screen_state.settings_revision, "{page} setting");
    let other_preset_index = other_preset_for(page, original_preset_index, stored_preset_index);
    let stored_screen_state = state.screen_state.clone();

    state.select_preset(other_preset_index);
    assert_eq!(
        expected_preset_default_state_label(page, other_preset_index),
        state.screen_state.state_label,
        "{page} leaked state across presets"
    );
    assert_eq!(
        "none", state.screen_state.last_action,
        "{page} leaked action across presets"
    );
    assert_eq!(
        0, state.screen_state.settings_revision,
        "{page} leaked setting across presets"
    );

    state.select_preset(stored_preset_index);
    assert_eq!(
        stored_screen_state,
        state.screen_state.clone(),
        "{page} lost preset-local state"
    );
    if stored_preset_index != original_preset_index {
        state.select_preset(original_preset_index);
        assert_eq!(
            action_screen_state,
            state.screen_state.clone(),
            "{page} lost original preset action state"
        );
    }
}

pub(super) fn other_preset_for(page: &str, original: usize, current: usize) -> usize {
    let preset_count = StoryPresetLabels::for_page(page).len();
    if preset_count <= 1 {
        return 0;
    }
    (0..preset_count)
        .find(|index| *index != original && *index != current)
        .unwrap_or(SECOND_PRESET_INDEX)
}

pub(super) fn expected_preset_default_state_label(page: &str, preset_index: usize) -> &'static str {
    match (page, preset_index) {
        ("checkbox", 1) => "checked=true",
        ("checkbox", 2) => "disabled=true",
        ("checkbox", 3) => "focused=true",
        ("toggle", 1) => "checked=true",
        _ => "idle",
    }
}

pub(super) fn other_page_for(page: &str) -> &'static str {
    if page == "button" {
        "text-button"
    } else {
        "button"
    }
}

pub(super) fn render_state(state: &StorybookWindowState) -> crate::visual::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}
