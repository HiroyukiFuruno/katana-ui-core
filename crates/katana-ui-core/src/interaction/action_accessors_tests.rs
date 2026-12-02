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

#[test]
fn interaction_state_actions_preserve_each_boolean_action_name() {
    let cases = [
        (
            UiAction::SetHover {
                target: UiStateId::new("hovered"),
                hovered: true,
            },
            "hover_start",
        ),
        (
            UiAction::SetHover {
                target: UiStateId::new("unhovered"),
                hovered: false,
            },
            "hover_end",
        ),
        (
            UiAction::SetDragging {
                target: UiStateId::new("dragging"),
                dragging: true,
            },
            "drag_start",
        ),
        (
            UiAction::SetDragging {
                target: UiStateId::new("not-dragging"),
                dragging: false,
            },
            "drag_end",
        ),
        (
            UiAction::SetOpen {
                target: UiStateId::new("opened"),
                open: true,
            },
            "open",
        ),
        (
            UiAction::SetOpen {
                target: UiStateId::new("closed"),
                open: false,
            },
            "close",
        ),
    ];

    for (action, name) in cases {
        assert_eq!(action.name(), name);
        assert_eq!(action.callback_log_action(), name);
    }
}
