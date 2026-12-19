use super::*;

#[test]
fn keyboard_shortcuts_cover_supported_and_rejected_boundaries() {
    let shortcut = |key, command_or_control, shift| {
        WorkspaceTabKeyboardInput::from_shortcut(WorkspaceTabKeyboardShortcut::new(
            key,
            command_or_control,
            shift,
        ))
    };

    assert_eq!(
        Some(WorkspaceTabKeyboardInput::CancelDrag),
        shortcut(WorkspaceTabKey::Escape, false, false)
    );
    assert_eq!(
        Some(WorkspaceTabKeyboardInput::CloseActiveTab),
        shortcut(WorkspaceTabKey::W, true, false)
    );
    assert_eq!(None, shortcut(WorkspaceTabKey::W, false, false));
    assert_eq!(None, shortcut(WorkspaceTabKey::Digit(10), true, false));
}

#[test]
fn keyboard_controller_covers_empty_unknown_and_wrap_boundaries() {
    let visible = visible_tabs();
    let first = WorkspaceTabId::new("first");
    let last = WorkspaceTabId::new("third");

    assert_eq!(
        Some(WorkspaceTabBarAction::SelectTab {
            tab_id: first.clone()
        }),
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::NextTab,
            Some(&last),
            &visible,
        )
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::SelectTab {
            tab_id: last.clone()
        }),
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::PreviousTab,
            Some(&first),
            &visible,
        )
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::CloseTab {
            tab_id: first.clone()
        }),
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::CloseActiveTab,
            Some(&first),
            &visible,
        )
    );
    assert_eq!(
        None,
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::NextTab,
            None,
            &visible,
        )
    );
    assert_eq!(
        None,
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::PreviousTab,
            Some(&WorkspaceTabId::new("hidden")),
            &visible,
        )
    );
    assert_eq!(
        None,
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::SelectVisible(4),
            Some(&first),
            &visible,
        )
    );
    assert_eq!(
        None,
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::SelectLastVisible,
            None,
            &[],
        )
    );
    assert_eq!(
        None,
        WorkspaceTabKeyboardController::action_for_input(
            &WorkspaceTabKeyboardInput::CancelDrag,
            Some(&first),
            &visible,
        )
    );
}
