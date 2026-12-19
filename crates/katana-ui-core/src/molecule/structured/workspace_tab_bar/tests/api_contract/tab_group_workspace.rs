use super::*;

#[test]
fn typed_options_cover_workspace_tab_and_group_contract() {
    let owned_tab_id = WorkspaceTabId::from("owned-tab".to_string());
    let owned_group_id = WorkspaceTabGroupId::from("owned-group".to_string());
    let tab = WorkspaceTab::new("draft", "Draft")
        .icon("<svg/>")
        .dirty(true)
        .pinned(true)
        .closeable(false)
        .groupable(false)
        .tone(WorkspaceTabTone::Warning)
        .tooltip("Unsaved")
        .group_id("docs")
        .accessibility_label("Draft modified");
    let group = WorkspaceTabGroup::new("docs", "Docs")
        .color("accent")
        .collapsed(true);

    assert_eq!("katana-ui-core/closeable-tab", CLOSEABLE_TAB_DRAG_TAG);
    assert_eq!(
        Some("<svg/>"),
        tab.icon.as_ref().map(|icon| icon.svg_source.as_str())
    );
    assert_eq!(WorkspaceTabTone::Warning, tab.tone);
    assert_eq!(
        Some("docs"),
        tab.group_id.as_ref().map(WorkspaceTabGroupId::as_str)
    );
    assert!(!tab.closeable);
    assert!(!tab.groupable);
    assert!(tab.dirty);
    assert!(tab.pinned);
    assert_eq!("accent", group.color);
    assert!(group.collapsed);
    assert_eq!("owned-tab", owned_tab_id.as_str());
    assert_eq!("owned-group", owned_group_id.as_str());
}

#[test]
fn legacy_workspace_tab_group_payload_deserializes_with_default_parent_group() {
    let payload = r##"{"id":"docs","label":"Docs","color":"#4a90d9","collapsed":true}"##;

    let result = serde_json::from_str::<WorkspaceTabGroup>(payload);
    assert!(result.is_ok(), "legacy payload must remain valid");
    let Ok(group) = result else {
        return;
    };

    assert_eq!(
        WorkspaceTabGroup::new("docs", "Docs")
            .color("#4a90d9")
            .collapsed(true),
        group
    );
    assert_eq!(None, group.parent_group_id);
}

#[test]
fn workspace_tab_icon_accepts_external_svg_props() {
    let tab = WorkspaceTab::new("search", "Search").svg_icon(
        UiIconProps::new("<svg data-icon=\"search\"/>")
            .view_box("0 0 16 16")
            .role("search")
            .paint_policy(UiSvgPaintPolicy::CurrentColor),
    );

    assert!(tab.icon.is_some());
    if let Some(icon) = tab.icon.as_ref() {
        assert_eq!("<svg data-icon=\"search\"/>", icon.svg_source);
        assert_eq!("0 0 16 16", icon.view_box);
        assert_eq!("search", icon.role);
        assert_eq!(UiSvgPaintPolicy::CurrentColor, icon.paint_policy);
    }
}

#[test]
fn context_command_sets_match_tab_and_group_state() {
    let pinned = WorkspaceTab::new("pinned", "Pinned").pinned(true);
    let regular = WorkspaceTab::new("regular", "Regular");
    let ungroupable = WorkspaceTab::new("virtual", "Virtual").groupable(false);
    let group = WorkspaceTabGroup::new("docs", "Docs").collapsed(true);

    let pinned_commands =
        WorkspaceTabContextMenu::tab_commands(&pinned, std::slice::from_ref(&group));
    let tab_commands =
        WorkspaceTabContextMenu::tab_commands(&regular, std::slice::from_ref(&group));
    let ungroupable_commands =
        WorkspaceTabContextMenu::tab_commands(&ungroupable, std::slice::from_ref(&group));
    let group_commands = WorkspaceTabContextMenu::group_commands(&group);

    assert_eq!(
        vec![
            WorkspaceTabContextCommand::Close,
            WorkspaceTabContextCommand::CloseOthers,
            WorkspaceTabContextCommand::CloseAll,
            WorkspaceTabContextCommand::CloseToRight,
            WorkspaceTabContextCommand::CloseToLeft,
            WorkspaceTabContextCommand::Pin,
            WorkspaceTabContextCommand::MoveToNewGroup,
            WorkspaceTabContextCommand::MoveToGroup,
        ],
        tab_commands
    );
    assert!(tab_commands.contains(&WorkspaceTabContextCommand::MoveToGroup));
    assert!(pinned_commands.contains(&WorkspaceTabContextCommand::Unpin));
    assert!(!pinned_commands.contains(&WorkspaceTabContextCommand::MoveToNewGroup));
    assert!(!pinned_commands.contains(&WorkspaceTabContextCommand::MoveToGroup));
    assert!(!ungroupable_commands.contains(&WorkspaceTabContextCommand::MoveToNewGroup));
    assert!(!ungroupable_commands.contains(&WorkspaceTabContextCommand::MoveToGroup));
    assert!(group_commands.contains(&WorkspaceGroupContextCommand::Rename));
    assert!(group_commands.contains(&WorkspaceGroupContextCommand::SetColor));
    assert!(group_commands.contains(&WorkspaceGroupContextCommand::Expand));
    assert!(group_commands.contains(&WorkspaceGroupContextCommand::Ungroup));
    assert!(group_commands.contains(&WorkspaceGroupContextCommand::Close));

    assert!(
        WorkspaceTabContextMenu::tab_commands_with_restore(
            &regular,
            std::slice::from_ref(&group),
            true
        )
        .contains(&WorkspaceTabContextCommand::RestoreClosed)
    );
    let group_submenu = WorkspaceTabContextMenu::tab_command_item(
        WorkspaceTabContextCommand::MoveToGroup,
        std::slice::from_ref(&group),
    );
    assert_eq!(ContextMenuItemKind::Submenu, group_submenu.kind);
}

#[test]
fn tab_context_menu_without_existing_groups_uses_direct_new_group_action() {
    let tab = WorkspaceTab::new("draft", "Draft");
    let anchor = ContextMenuAnchor::Pointer { x: 12, y: 24 };
    let menu = WorkspaceTabContextMenu::tab_menu("Tab menu", &tab, &[], anchor);
    let node = UiNode::from(menu);
    let items = &node.props().context_menu.items;

    assert_eq!("move-to-new-group", items[6].id);
    assert_eq!("Move to New Group", items[6].label);
    assert_eq!(ContextMenuItemKind::Action, items[6].kind);
    assert!(items[6].children.is_empty());
}
