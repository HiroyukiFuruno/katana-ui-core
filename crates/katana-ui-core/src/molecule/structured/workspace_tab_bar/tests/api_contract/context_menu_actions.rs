use super::*;

#[test]
fn all_tab_context_command_ids_round_trip_to_public_actions() {
    let tab_id = WorkspaceTabId::new("draft");
    let cases = [
        (
            WorkspaceTabContextCommand::Close,
            Some(WorkspaceTabBarAction::CloseTab {
                tab_id: tab_id.clone(),
            }),
        ),
        (
            WorkspaceTabContextCommand::CloseOthers,
            Some(WorkspaceTabBarAction::CloseOthers {
                tab_id: tab_id.clone(),
            }),
        ),
        (
            WorkspaceTabContextCommand::CloseAll,
            Some(WorkspaceTabBarAction::CloseAll),
        ),
        (
            WorkspaceTabContextCommand::CloseToRight,
            Some(WorkspaceTabBarAction::CloseToRight {
                tab_id: tab_id.clone(),
            }),
        ),
        (
            WorkspaceTabContextCommand::CloseToLeft,
            Some(WorkspaceTabBarAction::CloseToLeft {
                tab_id: tab_id.clone(),
            }),
        ),
        (
            WorkspaceTabContextCommand::RestoreClosed,
            Some(WorkspaceTabBarAction::RestoreClosedTab),
        ),
        (
            WorkspaceTabContextCommand::Pin,
            Some(WorkspaceTabBarAction::PinTab {
                tab_id: tab_id.clone(),
            }),
        ),
        (
            WorkspaceTabContextCommand::Unpin,
            Some(WorkspaceTabBarAction::UnpinTab {
                tab_id: tab_id.clone(),
            }),
        ),
        (WorkspaceTabContextCommand::MoveToNewGroup, None),
        (WorkspaceTabContextCommand::MoveToGroup, None),
    ];

    for (command, expected_action) in cases {
        assert_eq!(
            Some(command),
            WorkspaceTabContextCommand::from_id(command.id())
        );
        assert!(!command.label().is_empty());
        assert_eq!(expected_action, command.to_tab_action(tab_id.clone()));
    }
}

#[test]
fn context_menu_command_ids_round_trip_to_typed_actions() {
    let tab_id = WorkspaceTabId::new("draft");
    let command = WorkspaceTabContextCommand::from_id("close-to-right");
    let group_command = WorkspaceGroupContextCommand::from_id("collapse");

    assert_eq!(Some(WorkspaceTabContextCommand::CloseToRight), command);
    assert_eq!(
        Some(WorkspaceTabBarAction::CloseToRight {
            tab_id: tab_id.clone()
        }),
        command.and_then(|it| it.to_tab_action(tab_id))
    );
    assert_eq!(Some(WorkspaceGroupContextCommand::Collapse), group_command);
    assert_eq!(None, WorkspaceTabContextCommand::from_id("unknown"));
    assert_eq!(None, WorkspaceGroupContextCommand::from_id("unknown"));
}

#[test]
fn tab_context_menu_is_existing_context_menu_molecule() {
    let tab = WorkspaceTab::new("draft", "Draft");
    let group = WorkspaceTabGroup::new("docs", "Docs");
    let anchor = ContextMenuAnchor::Pointer { x: 12, y: 24 };
    let mut menu = WorkspaceTabContextMenu::tab_menu(
        "Tab menu",
        &tab,
        std::slice::from_ref(&group),
        anchor.clone(),
    );

    let node = UiNode::from(menu.clone());
    let opened = menu.apply_context_action(&ContextMenuAction::Open {
        anchor: anchor.clone(),
    });
    let selected = menu.apply_context_action(&ContextMenuAction::Activate { path: vec![5] });

    assert_eq!(UiNodeKind::ContextMenu, node.kind());
    assert_eq!(anchor, node.props().context_menu.anchor);
    assert_eq!("close", node.props().context_menu.items[0].id);
    assert_eq!("Close", node.props().context_menu.items[0].label);
    assert_eq!("pin", node.props().context_menu.items[5].id);
    assert_eq!(
        ContextMenuItemKind::Submenu,
        node.props().context_menu.items[6].kind
    );
    assert_eq!("Add to Group", node.props().context_menu.items[6].label);
    assert_eq!(
        "move-to-new-group",
        node.props().context_menu.items[6].children[0].id
    );
    assert_eq!(
        "move-to-group:docs",
        node.props().context_menu.items[6].children[1].id
    );
    assert_eq!("Docs", node.props().context_menu.items[6].children[1].label);
    assert_eq!("context_menu_opened", opened.name());
    assert_eq!(
        ContextMenuEvent::ItemSelected {
            path: vec![5],
            command: "pin".to_string()
        },
        selected
    );
}

#[test]
fn group_context_menu_is_existing_context_menu_molecule() {
    let group = WorkspaceTabGroup::new("docs", "Docs").collapsed(false);
    let anchor = ContextMenuAnchor::VirtualRect(crate::molecule::selection::ContextMenuRect::new(
        4, 8, 120, 28,
    ));
    let menu = WorkspaceTabContextMenu::group_menu("Group menu", &group, anchor.clone());
    let node = UiNode::from(menu);

    assert_eq!(UiNodeKind::ContextMenu, node.kind());
    assert_eq!(anchor, node.props().context_menu.anchor);
    assert_eq!("rename", node.props().context_menu.items[0].id);
    assert_eq!("set-color", node.props().context_menu.items[1].id);
    assert_eq!("collapse", node.props().context_menu.items[2].id);
    assert_eq!("move", node.props().context_menu.items[3].id);
    assert_eq!("ungroup", node.props().context_menu.items[4].id);
    assert_eq!("close-group", node.props().context_menu.items[5].id);
}
