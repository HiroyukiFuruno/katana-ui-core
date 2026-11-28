use super::*;

#[test]
fn non_tab_name_falls_back_when_called_with_a_tab_action() {
    let action = UiAction::tab_select(UiStateId::new("tabs"), "preview");

    assert_eq!("tab_action", action.non_tab_name());
}

#[test]
fn active_name_preserves_both_boolean_states() {
    assert_eq!("active_start", active_name(true));
    assert_eq!("active_end", active_name(false));
}
