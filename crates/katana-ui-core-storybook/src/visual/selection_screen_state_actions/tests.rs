use super::{SelectionScreenAction, SelectionScreenState};

#[test]
fn typed_focus_hover_keyboard_and_scroll_actions_cover_state_boundaries() {
    let mut state = SelectionScreenState::default();

    assert_eq!(
        "focus=true",
        state.apply(SelectionScreenAction::SelectFocus).state
    );
    assert_eq!(
        "hover=true",
        state.apply(SelectionScreenAction::SelectHover).state
    );
    assert_eq!(
        "hover=true",
        state.apply(SelectionScreenAction::SelectionListHover).state
    );
    state.apply(SelectionScreenAction::SelectionListKeyboardNext);
    assert_eq!(Some(0), state.selection_list_focus_index);

    assert_eq!(
        "scroll=1",
        state
            .apply(SelectionScreenAction::SelectionListScroll)
            .state
    );
    assert_eq!(
        "scroll=2",
        state
            .apply(SelectionScreenAction::SelectionListScroll)
            .state
    );
    assert_eq!(
        "scroll=3",
        state
            .apply(SelectionScreenAction::SelectionListScroll)
            .state
    );
    assert_eq!(
        "scroll=3",
        state
            .apply(SelectionScreenAction::SelectionListScroll)
            .state
    );
}
