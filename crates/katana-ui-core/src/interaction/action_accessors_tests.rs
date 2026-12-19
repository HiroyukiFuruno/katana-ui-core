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

#[test]
fn callback_scroll_and_split_actions_have_stable_names() {
    use crate::layout::SplitPaneResizeSource;
    use crate::render_model::{UiRect, UiScrollbarVisibility};
    let id = || UiStateId::new("panel");
    for (action, name) in [
        (UiAction::invoke_callback(id(), "save"), "callback_invoked"),
        (UiAction::scroll_to(id(), 0, 1), "scroll_to"),
        (UiAction::scroll_by(id(), 1, -1), "scroll_by"),
        (
            UiAction::scroll_into_view(id(), UiRect::new(0, 0, 1, 1)),
            "scroll_into_view",
        ),
        (
            UiAction::scrollbar_visibility(id(), UiScrollbarVisibility::Always),
            "scrollbar_visibility_changed",
        ),
        (
            UiAction::split_pane_set_ratio(id(), 50),
            "split_pane_set_ratio",
        ),
        (
            UiAction::split_pane_resize_by(id(), 1, SplitPaneResizeSource::Keyboard),
            "split_pane_resize_by",
        ),
        (
            UiAction::split_pane_reset_ratio(id()),
            "split_pane_reset_ratio",
        ),
        (
            UiAction::split_pane_start_resize(id()),
            "split_pane_start_resize",
        ),
        (
            UiAction::split_pane_end_resize(id()),
            "split_pane_end_resize",
        ),
    ] {
        assert_eq!(action.name(), name);
        assert_eq!(action.target(), &id());
    }
}
