use super::*;
use crate::render_model::{
    UI_TASK_SET_STATE_ACTION_ID, UiContextMenuProps, UiHostActionPayload, UiNodeKind,
    UiSlotActionSpec, UiSlotPlacement, UiSlotSpec, UiTextEntryProps,
};

#[test]
fn context_menu_item_typed_host_action_is_preserved_in_plan() {
    let menu = UiNode::new(UiNodeKind::ContextMenu, "task-context-menu").context_menu(
        UiContextMenuProps {
            items: vec![
                UiContextMenuItem::new("legacy-item-id", "完了", UiContextMenuItemKind::Radio)
                    .task_control_state_action("完了", "list", 2, "[x]"),
            ],
            ..UiContextMenuProps::default()
        },
    );

    let plans = UiHostActionPlan::collect_from_root(&menu);
    assert_eq!(1, plans.len());
    let plan = &plans[0];
    assert_eq!(UI_TASK_SET_STATE_ACTION_ID, plan.action_id);
    assert_eq!("完了", plan.label);
    assert!(plan.payload.is_empty());
    let payload = plan.task_control_state_action();
    assert!(matches!(
        payload,
        Some(payload)
            if payload.node_id == "list"
                && payload.row_index == 2
                && payload.state_id == "ui-task-state:list:2"
                && payload.marker == crate::render_model::UiTaskMarker::Done
    ));
}

#[test]
fn context_menu_item_without_typed_action_keeps_legacy_id_path_payload() {
    let menu = UiNode::new(UiNodeKind::ContextMenu, "editor-context-menu").context_menu(
        UiContextMenuProps {
            items: vec![UiContextMenuItem::action("copy", "Copy")],
            ..UiContextMenuProps::default()
        },
    );

    let plans = UiHostActionPlan::collect_from_root(&menu);
    assert_eq!(1, plans.len());
    let plan = &plans[0];
    assert_eq!("copy", plan.action_id);
    assert_eq!("Copy", plan.label);
    assert_eq!(UiHostActionKind::Command, plan.kind);
    assert!(plan.enabled);
    assert_eq!("path=0 kind=action", plan.payload);
    assert_eq!(UiHostActionPayload::None, plan.typed_payload);
}

#[test]
fn disabled_context_menu_item_keeps_plan_disabled() {
    let menu = UiNode::new(UiNodeKind::ContextMenu, "editor-context-menu").context_menu(
        UiContextMenuProps {
            items: vec![
                UiContextMenuItem::action("copy", "Copy")
                    .host_action(UiHostActionSpec::command("copy.explicit", "Copy"))
                    .disabled(true),
            ],
            ..UiContextMenuProps::default()
        },
    );

    let plans = UiHostActionPlan::collect_from_root(&menu);
    assert_eq!(1, plans.len());
    let plan = &plans[0];
    assert_eq!("copy.explicit", plan.action_id);
    assert!(!plan.enabled);
}

#[test]
fn disabled_context_menu_parent_keeps_item_plans_disabled() {
    let menu = UiNode::new(UiNodeKind::ContextMenu, "editor-context-menu")
        .context_menu(UiContextMenuProps {
            items: vec![UiContextMenuItem::action("copy", "Copy")],
            ..UiContextMenuProps::default()
        })
        .disabled(true);

    let plans = UiHostActionPlan::collect_from_root(&menu);
    assert_eq!(1, plans.len());
    assert!(!plans[0].enabled);
}

#[test]
fn task_context_menu_state_action_accessor_returns_target_identity() {
    let plan = UiHostActionPlan::new(
        UiNodeId::new("task-context-menu"),
        UiHostActionSpec::task_control_state("完了", "list", 3, "[x]"),
    );

    let action = plan.task_control_state_action();
    assert!(matches!(
        action,
        Some(action)
            if action.node_id == "list"
                && action.row_index == 3
                && action.state_id == "ui-task-state:list:3"
                && action.marker == crate::render_model::UiTaskMarker::Done
    ));
}

#[test]
fn text_entry_ignores_slots_without_a_callback() {
    let no_action = UiSlotSpec::new(UiSlotPlacement::Trailing, "plain");
    let mut empty_callback = UiSlotSpec::new(UiSlotPlacement::Trailing, "empty");
    empty_callback.action = Some(UiSlotActionSpec::new("empty", ""));
    let node = UiNode::new(UiNodeKind::Input, "input").text_entry(UiTextEntryProps {
        trailing_icon_buttons: vec![no_action, empty_callback],
        ..UiTextEntryProps::default()
    });

    assert!(UiHostActionPlan::collect_from_node(&node).is_empty());
}

#[test]
fn submenu_recurses_and_context_menu_kind_helpers_cover_all_variants() {
    let menu = UiNode::new(UiNodeKind::ContextMenu, "menu").context_menu(UiContextMenuProps {
        items: vec![
            UiContextMenuItem::new("submenu", "Submenu", UiContextMenuItemKind::Submenu)
                .child(UiContextMenuItem::action("copy", "Copy")),
        ],
        ..UiContextMenuProps::default()
    });

    let plans = UiHostActionPlan::collect_from_node(&menu);
    assert_eq!(1, plans.len());
    assert_eq!("path=0/0 kind=action", plans[0].payload);

    for (kind, action_kind, name) in [
        (
            UiContextMenuItemKind::Action,
            UiHostActionKind::Command,
            "action",
        ),
        (
            UiContextMenuItemKind::Toggle,
            UiHostActionKind::Custom,
            "toggle",
        ),
        (
            UiContextMenuItemKind::Radio,
            UiHostActionKind::Custom,
            "radio",
        ),
        (
            UiContextMenuItemKind::Submenu,
            UiHostActionKind::Custom,
            "submenu",
        ),
        (
            UiContextMenuItemKind::Section,
            UiHostActionKind::Custom,
            "section",
        ),
        (
            UiContextMenuItemKind::Divider,
            UiHostActionKind::Custom,
            "divider",
        ),
    ] {
        assert_eq!(action_kind, context_menu_host_action_kind(kind));
        assert_eq!(name, context_menu_kind_name(kind));
    }
}
