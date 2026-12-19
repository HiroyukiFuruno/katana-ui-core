use super::{
    ContextMenu, ContextMenuAction, ContextMenuAnchor, ContextMenuCloseReason, ContextMenuEvent,
    ContextMenuItem, ContextMenuItemKind, ContextMenuKeyboardInput, ContextMenuKeyboardIntent,
    ContextMenuKeyboardNavigator, ContextMenuPlacement, ContextMenuPlacementResolver,
    ContextMenuRect, ContextMenuSize, ContextMenuTypeAheadBuffer, ContextMenuViewport,
};

use crate::component::ComponentAction;

use crate::interaction::UiAction;

use crate::render_model::UiNode;

#[test]
fn placement_resolver_uses_priority_before_clamping() {
    let result = ContextMenuPlacementResolver::resolve(
        &ContextMenuAnchor::VirtualRect(ContextMenuRect::new(760, 540, 32, 28)),
        ContextMenuSize::new(180, 180),
        ContextMenuViewport::new(800, 600),
        &[
            ContextMenuPlacement::BelowStart,
            ContextMenuPlacement::AboveEnd,
            ContextMenuPlacement::LeftStart,
        ],
    );

    assert_eq!(ContextMenuPlacement::AboveEnd, result.placement);
    assert!(result.x >= 0);
    assert!(result.y >= 0);
}

#[test]
fn typeahead_buffer_resets_after_timeout() {
    let mut buffer = ContextMenuTypeAheadBuffer::new(1_000);

    assert_eq!("c", buffer.push("c", 100));
    assert_eq!("co", buffer.push("o", 400));
    assert_eq!("p", buffer.push("p", 1_800));
}

#[test]
fn submenu_typeahead_and_close_paths_preserve_state_events() {
    let mut menu = ContextMenu::new("context").items(sample_items());

    assert_eq!(
        ContextMenuEvent::SubmenuOpened { path: vec![3] },
        menu.apply_context_action(&ContextMenuAction::OpenSubmenu { path: vec![3] })
    );
    assert_eq!(
        ContextMenuEvent::SubmenuClosed { path: vec![3] },
        menu.apply_context_action(&ContextMenuAction::CloseSubmenu { path: vec![3] })
    );
    assert_eq!(
        ContextMenuEvent::TypeAheadMatched {
            prefix: "wr".to_string(),
            path: vec![4]
        },
        menu.apply_context_action(&ContextMenuAction::TypeAhead {
            prefix: "wr".to_string()
        })
    );
    assert_eq!(
        ContextMenuEvent::Closed {
            reason: ContextMenuCloseReason::OutsideClick
        },
        menu.apply_context_action(&ContextMenuAction::Close {
            reason: ContextMenuCloseReason::OutsideClick
        })
    );
}

#[path = "tests/items_keyboard_state.rs"]
mod items_keyboard_state;
use items_keyboard_state::sample_items;
