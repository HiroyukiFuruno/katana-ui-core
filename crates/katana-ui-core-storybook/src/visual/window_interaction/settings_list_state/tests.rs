use super::*;

#[test]
fn unknown_option_is_a_noop_and_scroll_label_clamps_at_three() {
    let mut state = SettingsListScreenState::default();
    let initial = state.clone();

    state.apply_option("settings_list.unknown");
    assert_eq!(initial, state);

    assert_eq!(
        "scroll=1",
        state.apply_action(SettingsListStoryAction::Scroll).state
    );
    assert_eq!(
        "scroll=2",
        state.apply_action(SettingsListStoryAction::Scroll).state
    );
    assert_eq!(
        "scroll=3",
        state.apply_action(SettingsListStoryAction::Scroll).state
    );
    assert_eq!(
        "scroll=3",
        state.apply_action(SettingsListStoryAction::Scroll).state
    );
}
