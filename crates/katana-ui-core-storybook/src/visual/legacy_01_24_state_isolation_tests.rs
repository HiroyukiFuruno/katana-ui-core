use super::*;

#[test]
fn legacy_01_24_state_is_isolated_by_page_and_preset() {
    for case in legacy_01_24_contracts() {
        assert_state_isolated_by_page_and_preset(case);
    }
}

fn assert_state_isolated_by_page_and_preset(case: &LegacyPageContract) {
    let mut state = StorybookWindowState::default();
    state.select_page(case.page);
    assert!(click_preview(&mut state, case.page), "{} click", case.label);
    assert!(
        click_settings(&mut state, case.page),
        "{} settings",
        case.label
    );
    let stored_preset_index = state.preset_index;
    let stored = state.screen_state.clone();
    assert_page_state_isolation(&mut state, case, &stored);
    assert_preset_state_isolation(&mut state, case, stored_preset_index, &stored);
}

fn assert_page_state_isolation(
    state: &mut StorybookWindowState,
    case: &LegacyPageContract,
    stored: &crate::visual::screen_state::StorybookScreenState,
) {
    state.select_page(other_page(case.page));
    assert_eq!(
        "idle", state.screen_state.state_label,
        "{} page leak",
        case.label
    );
    assert_eq!(
        "none", state.screen_state.last_action,
        "{} action leak",
        case.label
    );
    assert_eq!(
        0, state.screen_state.settings_revision,
        "{} setting leak",
        case.label
    );
    state.select_page(case.page);
    assert_eq!(
        *stored,
        state.screen_state.clone(),
        "{} page restore",
        case.label
    );
}

fn assert_preset_state_isolation(
    state: &mut StorybookWindowState,
    case: &LegacyPageContract,
    stored_preset_index: usize,
    stored: &crate::visual::screen_state::StorybookScreenState,
) {
    if StoryPresetLabels::for_page(case.page).len() <= SECOND_PRESET_INDEX {
        return;
    }
    let other_preset_index = other_preset_index(case.page, stored_preset_index);
    state.select_preset(other_preset_index);
    assert_eq!(
        expected_preset_default_state_label(case.page, other_preset_index),
        state.screen_state.state_label,
        "{} preset leak",
        case.label
    );
    state.select_preset(stored_preset_index);
    assert_eq!(
        *stored,
        state.screen_state.clone(),
        "{} preset restore",
        case.label
    );
}
