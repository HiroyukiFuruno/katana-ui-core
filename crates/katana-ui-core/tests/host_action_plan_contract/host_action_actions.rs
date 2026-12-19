use super::*;

#[test]
fn text_entry_host_actions_ignore_missing_and_empty_callbacks() {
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
fn disabled_nodes_keep_host_action_ids_but_mark_them_disabled() {
    let tree = UiTree::new(Button::new("Copy").command(APP_TOOLBAR_COPY).disabled(true));

    let actions = UiHostActionPlan::collect_from_tree(&tree);

    assert!(has_disabled(&actions, APP_TOOLBAR_COPY));
}

#[test]
fn context_menu_items_are_collected_as_host_actions() {
    let tree = UiTree::new(
        ContextMenu::new("Editor menu")
            .item(ContextMenuItem::action(MENU_COPY, "Copy"))
            .item(
                ContextMenuItem::new("insert", "Insert", ContextMenuItemKind::Submenu)
                    .child(ContextMenuItem::action(MENU_TABLE, "Table")),
            )
            .item(
                ContextMenuItem::new(MENU_WRAP, "Wrap lines", ContextMenuItemKind::Toggle)
                    .checked(true),
            )
            .item(ContextMenuItem::action(MENU_DISABLED, "Disabled").disabled(true)),
    );

    let actions = UiHostActionPlan::collect_from_tree(&tree);

    assert!(has_enabled_kind(
        &actions,
        MENU_COPY,
        UiHostActionKind::Command
    ));
    assert!(has_enabled_kind(
        &actions,
        MENU_TABLE,
        UiHostActionKind::Command
    ));
    assert!(has_enabled_kind(
        &actions,
        MENU_WRAP,
        UiHostActionKind::Custom
    ));
    assert!(has_disabled(&actions, MENU_DISABLED));
    assert!(has_payload(&actions, MENU_TABLE, "path=1/0 kind=action"));
}

#[test]
fn task_control_action_is_typed_from_host_action_plan() {
    let plan = UiHostActionPlan::new(
        "checkbox".into(),
        UiHostActionSpec::task_control("Toggle task", "list-node", 2),
    );

    assert!(plan.payload.is_empty());
    let target = plan.task_control_target();
    assert!(
        target.is_some(),
        "task host action should expose typed target"
    );
    let Some(target) = target else {
        return;
    };
    assert_eq!("list-node", target.node_id);
    assert_eq!(2, target.row_index);
    assert_eq!("ui-task-state:list-node:2", target.state_id);

    let action = plan.task_control_action("[/]");
    assert!(
        action.is_some(),
        "task host action should become typed task action"
    );
    let Some(action) = action else {
        return;
    };

    assert_eq!("list-node", action.node_id);
    assert_eq!(2, action.row_index);
    assert_eq!(UiTaskMarker::Progress, action.current_marker);
    assert_eq!("ui-task-state:list-node:2", action.state_id);
    assert_eq!(
        "ui.task.state.progress",
        action.current_marker.context_menu_item_id()
    );
    assert_eq!(
        Some(UiTaskMarker::Progress),
        UiTaskMarker::from_context_menu_item_id("ui.task.state.progress")
    );
    assert!(action.menu_items.is_empty());
}

#[test]
fn task_control_action_rejects_legacy_string_payload_contract() {
    let plan = UiHostActionPlan::new(
        "checkbox".into(),
        UiHostActionSpec::command(UI_TASK_TOGGLE_ACTION_ID, "Toggle task").payload("list-node:2"),
    );

    assert!(plan.task_control_target().is_none());
    assert!(plan.task_control_action("[/]").is_none());
}

#[test]
fn blank_text_links_and_non_dispatching_context_menu_children_are_ignored() {
    let mut blank_link = UiTextSpan::plain("blank");
    blank_link.link_target = "   ".to_string();
    let tree = UiTree::new(
        Column::new()
            .child(Text::new("Blank link").text_spans(vec![blank_link]))
            .child(
                ContextMenu::new("Menu").item(
                    ContextMenuItem::new("section", "Section", ContextMenuItemKind::Section)
                        .child(ContextMenuItem::action("hidden", "Hidden")),
                ),
            ),
    );

    let actions = UiHostActionPlan::collect_from_tree(&tree);
    assert!(
        !actions
            .iter()
            .any(|action| action.action_id == UI_LINK_OPEN_ACTION_ID)
    );
    assert!(!actions.iter().any(|action| action.action_id == "hidden"));
}

pub(super) fn has_disabled(actions: &[UiHostActionPlan], action_id: &str) -> bool {
    actions
        .iter()
        .any(|action| action.action_id == action_id && !action.enabled)
}

pub(super) fn has_payload(actions: &[UiHostActionPlan], action_id: &str, payload: &str) -> bool {
    actions
        .iter()
        .any(|action| action.action_id == action_id && action.payload == payload)
}
