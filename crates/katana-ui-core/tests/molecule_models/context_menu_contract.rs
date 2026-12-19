use katana_ui_core::atom::Text;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiActionSource};

use katana_ui_core::molecule::{
    ChoiceItem, ContextMenu, ContextMenuAction, ContextMenuAnchor, ContextMenuCloseReason,
    ContextMenuEvent, ContextMenuItem, ContextMenuItemKind, ContextMenuKeyboardInput,
    ContextMenuKeyboardNavigator, ContextMenuPlacement, ContextMenuPlacementResolver,
    ContextMenuRect, ContextMenuSize, ContextMenuViewport,
};

use katana_ui_core::render_model::{UiNodeKind, UiTree};

#[test]
fn context_menu_open_highlight_activate_and_close_emit_events() {
    let mut menu = ContextMenu::new("Explorer menu")
        .item(ContextMenuItem::action("rename", "Rename").disabled(true))
        .item(ContextMenuItem::action("delete", "Delete"));

    let opened = menu.apply_context_action(&ContextMenuAction::Open {
        anchor: ContextMenuAnchor::VirtualRect(ContextMenuRect::new(8, 16, 24, 24)),
    });
    let highlighted = menu.apply_context_action(&ContextMenuAction::Highlight { path: vec![1] });
    let selected = menu.apply_context_action(&ContextMenuAction::Activate { path: vec![1] });
    let closed = menu.apply_context_action(&ContextMenuAction::Close {
        reason: ContextMenuCloseReason::Escape,
    });

    assert_eq!("context_menu_opened", opened.name());
    assert_eq!(
        ContextMenuEvent::ItemHighlighted { path: vec![1] },
        highlighted
    );
    assert_eq!(
        ContextMenuEvent::ItemSelected {
            path: vec![1],
            command: "delete".to_string()
        },
        selected
    );
    assert_eq!("context_menu_closed", closed.name());
    assert_eq!(5, menu.callback_log().len());
    assert!(matches!(
        menu.callback_log().get(3),
        Some(ContextMenuEvent::Closed {
            reason: ContextMenuCloseReason::Selected
        })
    ));
}

#[test]
fn placement_flips_to_first_fitting_priority() {
    let result = ContextMenuPlacementResolver::resolve(
        &ContextMenuAnchor::VirtualRect(ContextMenuRect::new(740, 520, 40, 32)),
        ContextMenuSize::new(180, 140),
        ContextMenuViewport::new(800, 600),
        &[
            ContextMenuPlacement::BelowStart,
            ContextMenuPlacement::AboveEnd,
            ContextMenuPlacement::LeftStart,
        ],
    );

    assert_eq!(ContextMenuPlacement::AboveEnd, result.placement);
    assert!(result.x + 180 <= 792);
    assert!(result.y >= 8);
}

#[test]
fn keyboard_navigation_skips_non_selectable_items() {
    let items = vec![
        ContextMenuItem::new("section", "Edit", ContextMenuItemKind::Section),
        ContextMenuItem::action("copy", "Copy").disabled(true),
        ContextMenuItem::action("paste", "Paste"),
        ContextMenuItem::new("divider", "", ContextMenuItemKind::Divider),
        ContextMenuItem::action("rename", "Rename"),
    ];

    assert_eq!(
        Some(2),
        ContextMenuKeyboardNavigator::move_highlight(&items, None, &ContextMenuKeyboardInput::Home)
    );
    assert_eq!(
        Some(4),
        ContextMenuKeyboardNavigator::move_highlight(
            &items,
            Some(2),
            &ContextMenuKeyboardInput::ArrowDown
        )
    );
    assert_eq!(
        Some(4),
        ContextMenuKeyboardNavigator::move_highlight(
            &items,
            Some(2),
            &ContextMenuKeyboardInput::TypeAhead("re".to_string())
        )
    );
}

#[path = "context_menu_contract/context_menu_item.rs"]
mod context_menu_item;
