use super::*;

#[test]
fn context_commands_map_to_public_tab_actions() {
    let tab_id = WorkspaceTabId::new("draft");

    assert_eq!(
        Some(WorkspaceTabBarAction::CloseTab {
            tab_id: tab_id.clone()
        }),
        WorkspaceTabContextCommand::Close.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::CloseOthers {
            tab_id: tab_id.clone()
        }),
        WorkspaceTabContextCommand::CloseOthers.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::CloseAll),
        WorkspaceTabContextCommand::CloseAll.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::PinTab {
            tab_id: tab_id.clone()
        }),
        WorkspaceTabContextCommand::Pin.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        None,
        WorkspaceTabContextCommand::MoveToGroup.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        WorkspaceTabBarAction::MoveToGroup {
            tab_id: tab_id.clone(),
            target: WorkspaceTabGroupTarget::Existing(WorkspaceTabGroupId::new("docs")),
        },
        WorkspaceTabContextCommand::move_to_existing_group_action(
            tab_id.clone(),
            WorkspaceTabGroupId::new("docs"),
        )
    );
    assert_eq!(
        WorkspaceTabBarAction::MoveToGroup {
            tab_id,
            target: WorkspaceTabGroupTarget::NewGroup(WorkspaceTabGroup::new("notes", "Notes")),
        },
        WorkspaceTabContextCommand::move_to_new_group_action(
            WorkspaceTabId::new("draft"),
            WorkspaceTabGroup::new("notes", "Notes"),
        )
    );
    assert_eq!(
        "move-to-group:docs",
        WorkspaceTabContextCommand::move_to_group_item_id(&WorkspaceTabGroupId::new("docs"))
    );
    assert_eq!(
        Some(WorkspaceTabGroupId::new("docs")),
        WorkspaceTabContextCommand::move_to_group_id_from_item_id("move-to-group:docs")
    );
    assert_eq!(
        None,
        WorkspaceTabContextCommand::move_to_group_id_from_item_id("move-to-group")
    );
}

#[test]
fn group_context_commands_map_to_public_actions() {
    let expanded = WorkspaceTabGroup::new("docs", "Docs").collapsed(false);
    let collapsed = WorkspaceTabGroup::new("docs", "Docs").collapsed(true);

    for command in [
        WorkspaceGroupContextCommand::Rename,
        WorkspaceGroupContextCommand::SetColor,
        WorkspaceGroupContextCommand::Collapse,
        WorkspaceGroupContextCommand::Expand,
        WorkspaceGroupContextCommand::Move,
        WorkspaceGroupContextCommand::Ungroup,
        WorkspaceGroupContextCommand::Close,
    ] {
        assert_eq!(
            Some(command),
            WorkspaceGroupContextCommand::from_id(command.id())
        );
        assert!(!command.label().is_empty());
    }

    assert_eq!(
        Some(WorkspaceTabBarAction::ToggleGroupCollapse {
            group_id: WorkspaceTabGroupId::new("docs")
        }),
        WorkspaceGroupContextCommand::Collapse.to_group_action(&expanded)
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::ToggleGroupCollapse {
            group_id: WorkspaceTabGroupId::new("docs")
        }),
        WorkspaceGroupContextCommand::Expand.to_group_action(&collapsed)
    );
    assert_eq!(
        None,
        WorkspaceGroupContextCommand::Collapse.to_group_action(&collapsed)
    );
    assert_eq!(
        None,
        WorkspaceGroupContextCommand::Rename.to_group_action(&expanded)
    );
    assert_eq!(
        None,
        WorkspaceGroupContextCommand::Move.to_group_action(&expanded)
    );
    assert_eq!(
        None,
        WorkspaceGroupContextCommand::SetColor.to_group_action(&expanded)
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::Ungroup {
            group_id: WorkspaceTabGroupId::new("docs")
        }),
        WorkspaceGroupContextCommand::Ungroup.to_group_action(&expanded)
    );
    assert_eq!(
        Some(WorkspaceTabBarAction::CloseGroup {
            group_id: WorkspaceTabGroupId::new("docs")
        }),
        WorkspaceGroupContextCommand::Close.to_group_action(&expanded)
    );
    assert_eq!(
        WorkspaceTabBarAction::RenameGroup {
            group_id: WorkspaceTabGroupId::new("docs"),
            label: "Reference".to_string()
        },
        WorkspaceGroupContextCommand::rename_group_action(
            WorkspaceTabGroupId::new("docs"),
            "Reference",
        )
    );
    assert_eq!(
        WorkspaceTabBarAction::MoveGroup {
            group_id: WorkspaceTabGroupId::new("docs"),
            to_index: 1
        },
        WorkspaceGroupContextCommand::move_group_action(WorkspaceTabGroupId::new("docs"), 1)
    );
    assert_eq!(
        WorkspaceTabBarAction::SetGroupColor {
            group_id: WorkspaceTabGroupId::new("docs"),
            color: "#5aa65a".to_string()
        },
        WorkspaceGroupContextCommand::set_group_color_action(
            WorkspaceTabGroupId::new("docs"),
            "#5aa65a",
        )
    );
}
