use katana_ui_core::adapter_contract::AdapterActionBridge;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::UiAction;

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::widget::atoms::Input;

use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabContextCommand, CloseableTabContextMenu, CloseableTabGroup,
    CloseableTabGroupContextCommand, CloseableTabGroupId, CloseableTabGroupTarget, CloseableTabId,
    CloseableTabStrip, CloseableTabStripAction, CloseableTabStripEvent, ContextMenuAnchor,
    ContextMenuItem, ContextMenuItemKind,
};

#[path = "generic_rust_app_contract/support.rs"]
mod support;

#[test]
fn generic_app_tabs_context_commands_map_to_typed_actions() {
    let tab_id = CloseableTabId::new("editor");
    let menu = CloseableTabContextMenu::menu(
        "Tab menu",
        ContextMenuAnchor::NodeId("editor-tab".to_string()),
        vec![ContextMenuItem::action("split-right", "Split Right")],
    );
    let menu_node = katana_ui_core::render_model::UiNode::from(menu);

    assert_eq!(
        Some(CloseableTabStripAction::CloseOthers {
            tab_id: tab_id.clone()
        }),
        CloseableTabContextCommand::CloseOthers.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        Some(CloseableTabStripAction::PinTab {
            tab_id: tab_id.clone()
        }),
        CloseableTabContextCommand::Pin.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        None,
        CloseableTabContextCommand::MoveToNewGroup.to_tab_action(tab_id.clone())
    );
    assert_eq!(
        CloseableTabStripAction::MoveToGroup {
            tab_id: tab_id.clone(),
            target: CloseableTabGroupTarget::Existing(CloseableTabGroupId::new("docs")),
        },
        CloseableTabContextCommand::move_to_existing_group_action(
            tab_id.clone(),
            CloseableTabGroupId::new("docs"),
        )
    );
    assert_eq!(
        CloseableTabStripAction::MoveToGroup {
            tab_id,
            target: CloseableTabGroupTarget::NewGroup(CloseableTabGroup::new("notes", "Notes")),
        },
        CloseableTabContextCommand::move_to_new_group_action(
            CloseableTabId::new("editor"),
            CloseableTabGroup::new("notes", "Notes"),
        )
    );
    let group_item_id =
        CloseableTabContextCommand::move_to_group_item_id(&CloseableTabGroupId::new("docs"));
    let tab = CloseableTab::new("editor", "Editor");
    let group = CloseableTabGroup::new("docs", "Docs");
    let tab_menu = CloseableTabContextMenu::tab_menu(
        "Tab menu",
        &tab,
        std::slice::from_ref(&group),
        ContextMenuAnchor::NodeId("editor-tab".to_string()),
    );
    let tab_menu_node = katana_ui_core::render_model::UiNode::from(tab_menu);
    assert_eq!("move-to-group:docs", group_item_id);
    assert_eq!(
        Some(CloseableTabGroupId::new("docs")),
        CloseableTabContextCommand::move_to_group_id_from_item_id(group_item_id.as_str())
    );
    assert_eq!(
        ContextMenuItemKind::Submenu,
        tab_menu_node.props().context_menu.items[6].kind
    );
    assert_eq!(
        "move-to-new-group",
        tab_menu_node.props().context_menu.items[6].children[0].id
    );
    assert_eq!(
        "move-to-group:docs",
        tab_menu_node.props().context_menu.items[6].children[1].id
    );
    assert_eq!(
        Some(CloseableTabContextCommand::CloseToRight),
        CloseableTabContextCommand::from_id("close-to-right")
    );
    assert_eq!(
        Some(CloseableTabStripAction::RestoreClosedTab),
        CloseableTabContextCommand::RestoreClosed.to_tab_action(CloseableTabId::new("editor"))
    );
    assert_eq!(
        Some(CloseableTabGroupContextCommand::Collapse),
        CloseableTabGroupContextCommand::from_id("collapse")
    );
    assert_eq!(
        Some(CloseableTabStripAction::ToggleGroupCollapse {
            group_id: CloseableTabGroupId::new("docs")
        }),
        CloseableTabGroupContextCommand::Collapse
            .to_group_action(&CloseableTabGroup::new("docs", "Docs"))
    );
    assert_eq!(
        CloseableTabStripAction::MoveGroup {
            group_id: CloseableTabGroupId::new("docs"),
            to_index: 1
        },
        CloseableTabGroupContextCommand::move_group_action(CloseableTabGroupId::new("docs"), 1)
    );
    assert_eq!(
        CloseableTabStripAction::RenameGroup {
            group_id: CloseableTabGroupId::new("docs"),
            label: "Reference".to_string()
        },
        CloseableTabGroupContextCommand::rename_group_action(
            CloseableTabGroupId::new("docs"),
            "Reference",
        )
    );
    assert_eq!(
        CloseableTabStripAction::SetGroupColor {
            group_id: CloseableTabGroupId::new("docs"),
            color: "#5aa65a".to_string()
        },
        CloseableTabGroupContextCommand::set_group_color_action(
            CloseableTabGroupId::new("docs"),
            "#5aa65a",
        )
    );
    assert_eq!("split-right", menu_node.props().context_menu.items[0].id);
}

#[path = "generic_rust_app_action_contract/action_close_closeable.rs"]
mod action_close_closeable;

#[path = "generic_rust_app_action_contract/adapter_generic_tab.rs"]
mod adapter_generic_tab;

#[path = "generic_rust_app_action_contract/generic_app_actions.rs"]
mod generic_app_actions;
