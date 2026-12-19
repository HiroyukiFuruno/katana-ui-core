use super::*;

use crate::interaction::placement::Size;

use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeDropdown, CommandChromeDropdownItem,
    CommandChromeDropdownLayout, CommandChromeDropdownTrigger, CommandChromeOpenDropdown,
    CommandChromeToolbarAction, CommandChromeToolbarEvent, FloatingCommandToolbarCloseReason,
    FloatingCommandToolbarLayout,
};

fn assert_dropdown_lifecycle(toolbar_floating: &mut FloatingCommandToolbar) {
    let dropdown_open = toolbar_floating.apply_action(FloatingCommandToolbarAction::Toolbar {
        action: CommandChromeToolbarAction::Activate {
            action_id: "format".into(),
        },
    });
    assert!(matches!(
        dropdown_open.first(),
        Some(FloatingCommandToolbarEvent::FocusRetained)
    ));
    let escape = toolbar_floating.apply_action(FloatingCommandToolbarAction::Dismiss {
        reason: FloatingCommandToolbarCloseReason::Escape,
    });
    assert!(matches!(
        escape.first(),
        Some(FloatingCommandToolbarEvent::FocusRetained)
    ));
    assert!(
        !escape
            .iter()
            .any(|event| matches!(event, FloatingCommandToolbarEvent::Closed { .. }))
    );
}

#[path = "tests/toolbar_close_cover.rs"]
mod toolbar_close_cover;

#[path = "tests/toolbar_open_floating.rs"]
mod toolbar_open_floating;
use toolbar_open_floating::floating;
