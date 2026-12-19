use super::*;

#[test]
fn context_menu_renders_typed_anchor_items_and_state() {
    let tree = UiTree::new(
        ContextMenu::new("Editor menu")
            .anchor(ContextMenuAnchor::Pointer { x: 120, y: 64 })
            .placement_used(ContextMenuPlacement::BelowStart)
            .focus_return_target("editor")
            .item(ContextMenuItem::action("copy", "Copy").shortcut("Cmd+C"))
            .item(ContextMenuItem::new(
                "view",
                "View",
                ContextMenuItemKind::Submenu,
            )),
    );
    let root = tree.root();

    assert_eq!(UiNodeKind::ContextMenu, root.kind());
    assert_eq!(2, root.props().context_menu.items.len());
    assert_eq!("editor", root.props().context_menu.focus_return_target);
    assert_eq!(
        ContextMenuAnchor::Pointer { x: 120, y: 64 },
        root.props().context_menu.anchor
    );
}

#[test]
fn context_menu_projects_sizing_delay_items_and_consumer_children() {
    let tree = UiTree::new(
        ContextMenu::new("Editor menu")
            .placement_priority(vec![
                ContextMenuPlacement::AboveStart,
                ContextMenuPlacement::BelowStart,
            ])
            .min_width(240)
            .max_height(320)
            .submenu_open_delay_ms(175)
            .highlighted_path(vec![0])
            .items(vec![ContextMenuItem::action("copy", "Copy")])
            .child(Text::new("Consumer footer")),
    );
    let props = &tree.root().props().context_menu;

    assert_eq!(240, props.min_width);
    assert_eq!(320, props.max_height);
    assert_eq!(175, props.submenu_open_delay_ms);
    assert_eq!(vec![0], props.highlighted_path);
    assert_eq!(1, props.items.len());
    assert_eq!("Consumer footer", tree.root().children()[0].props().label);
}

#[test]
fn context_menu_disabled_activation_is_blocked_without_closing() {
    let mut menu = ContextMenu::new("Explorer menu")
        .item(ContextMenuItem::action("rename", "Rename").disabled(true))
        .item(ContextMenuItem::action("delete", "Delete"));

    menu.apply_context_action(&ContextMenuAction::Open {
        anchor: ContextMenuAnchor::VirtualRect(ContextMenuRect::new(8, 16, 24, 24)),
    });
    let blocked = menu.apply_context_action(&ContextMenuAction::Activate { path: vec![0] });
    let node = UiTree::new(menu).root().clone();

    assert_eq!(
        ContextMenuEvent::ItemActivationBlocked { path: vec![0] },
        blocked
    );
    assert!(node.props().interaction.open);
    assert_eq!(vec![0], node.props().context_menu.highlighted_path);
}

#[test]
fn context_menu_submenus_get_unique_state_ids() {
    let menu = ContextMenu::new("Nested menu")
        .item(
            ContextMenuItem::new("insert", "Insert", ContextMenuItemKind::Submenu)
                .child(ContextMenuItem::action("table", "Table")),
        )
        .item(
            ContextMenuItem::new("view", "View", ContextMenuItemKind::Submenu)
                .child(ContextMenuItem::action("preview", "Preview")),
        );
    let submenu_ids = menu.submenu_state_ids();

    assert_eq!(2, submenu_ids.len());
    assert_ne!(submenu_ids[0], submenu_ids[1]);
    assert!(submenu_ids.iter().all(|it| it != menu.state_id()));
}

#[test]
fn context_menu_supports_generic_ui_actions() {
    let mut menu = ContextMenu::new("Tab menu").item(ContextMenuItem::action("close", "Close"));
    let target = UiTree::new(menu.clone()).root().props().state_id.clone();

    let result = menu.apply_action(&UiAction::Press {
        target: target.clone(),
        source: UiActionSource::Click,
    });
    assert!(result.handled);

    let open = menu.apply_action(&UiAction::SetOpen { target, open: true });
    assert!(open.handled);
    assert!(open.after.open);
}

#[test]
fn context_menu_invokes_callback_as_item_activation() {
    let mut menu = ContextMenu::new("Tab menu")
        .item(ContextMenuItem::action("close", "Close").disabled(true))
        .item(
            ContextMenuItem::new("insert", "Insert", ContextMenuItemKind::Submenu)
                .child(ContextMenuItem::action("table", "Table")),
        );
    let target = UiTree::new(menu.clone()).root().props().state_id.clone();

    let disabled = menu.apply_action(&UiAction::invoke_callback(target.clone(), "close"));
    let activated = menu.apply_action(&UiAction::invoke_callback(target, "table"));

    assert!(!disabled.handled);
    assert!(activated.handled);
    assert_eq!("table", activated.callback_log[0].action);
    assert!(!activated.after.open);
    assert!(matches!(
        menu.callback_log().first(),
        Some(ContextMenuEvent::ItemSelected { path, command })
            if path == &vec![1, 0] && command == "table"
    ));
}

#[test]
fn choice_item_converts_to_context_menu_action_item() {
    let item = ContextMenuItem::from(ChoiceItem::new("open", "Open").disabled(true));

    assert_eq!("open", item.id);
    assert_eq!("Open", item.label);
    assert!(item.disabled);
    assert_eq!(ContextMenuItemKind::Action, item.kind);
}

#[test]
fn keyboard_navigation_returns_none_when_no_item_is_selectable() {
    let items = vec![
        ContextMenuItem::new("section", "Section", ContextMenuItemKind::Section),
        ContextMenuItem::action("disabled", "Disabled").disabled(true),
    ];

    assert_eq!(
        None,
        ContextMenuKeyboardNavigator::move_highlight(
            &items,
            None,
            &ContextMenuKeyboardInput::ArrowDown,
        )
    );
}
