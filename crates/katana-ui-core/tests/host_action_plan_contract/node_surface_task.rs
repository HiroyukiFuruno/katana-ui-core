use super::*;

#[test]
fn task_control_action_from_root_includes_current_marker_and_menu_items() {
    let tree = UiTree::new(
        UiNode::from(Checkbox::new("Doing").checked(true).value("[/]"))
            .context_menu(task_context_menu())
            .host_action(UiHostActionSpec::task_control(
                "Toggle task",
                "list-node",
                2,
            )),
    );
    let plan = UiHostActionPlan::collect_from_tree(&tree)
        .into_iter()
        .find(|action| action.action_id == UI_TASK_TOGGLE_ACTION_ID);
    assert!(plan.is_some(), "task host action");
    let Some(plan) = plan else {
        return;
    };

    let action = plan.task_control_action_from_root(tree.root());
    assert!(action.is_some(), "task action should use KUC root contract");
    let Some(action) = action else {
        return;
    };

    assert_eq!("list-node", action.node_id);
    assert_eq!(2, action.row_index);
    assert_eq!(UiTaskMarker::Progress, action.current_marker);
    assert_eq!(4, action.menu_items.len());
    assert_eq!("ui.task.state.progress", action.menu_items[2].item_id);
    assert_eq!(UiTaskMarker::Progress, action.menu_items[2].marker);
    assert!(action.menu_items[2].checked);
}

#[test]
fn task_control_action_from_root_uses_child_checkbox_contract_for_row_actions() {
    let checkbox = UiNode::from(Checkbox::new("").checked(false).value("[ ]"))
        .context_menu(task_context_menu());
    let tree = UiTree::new(
        UiNode::from(Row::new().child(checkbox).child(Text::new("Nested task"))).host_action(
            UiHostActionSpec::task_control("Toggle task", "list-node", 4),
        ),
    );
    let plan = UiHostActionPlan::collect_from_tree(&tree)
        .into_iter()
        .find(|action| action.action_id == UI_TASK_TOGGLE_ACTION_ID);
    assert!(plan.is_some(), "task host action");
    let Some(plan) = plan else {
        return;
    };

    let action = plan.task_control_action_from_root(tree.root());
    assert!(
        action.is_some(),
        "row action should use child checkbox KUC contract"
    );
    let Some(action) = action else {
        return;
    };

    assert_eq!("list-node", action.node_id);
    assert_eq!(4, action.row_index);
    assert_eq!(UiTaskMarker::Empty, action.current_marker);
    assert_eq!(4, action.menu_items.len());
}

pub(super) fn surface_controls_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_PRIMARY, "Primary").enabled(false),
    )
}

pub(super) fn surface_zoom_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_ZOOM_IN, "Zoom in"),
    )
}

pub(super) fn surface_fit_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_FIT, "Fit surface"),
    )
}

pub(super) fn secondary_surface_fit_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_SECONDARY_FIT, "Fit surface"),
    )
}

pub(super) fn secondary_surface_zoom_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_SECONDARY_ZOOM, "Zoom surface"),
    )
}

pub(super) fn surface_fullscreen_node() -> UiNode {
    UiNode::from(Stack::new().child(Text::new("surface"))).host_action(
        UiHostActionSpec::surface_control(UI_SURFACE_FULLSCREEN, "Fullscreen"),
    )
}

pub(super) fn task_context_menu() -> UiContextMenuProps {
    UiContextMenuProps {
        items: UiTaskMarker::ALL
            .into_iter()
            .map(|marker| {
                UiContextMenuItem::new(
                    marker.context_menu_item_id(),
                    marker.marker(),
                    UiContextMenuItemKind::Radio,
                )
                .checked(marker == UiTaskMarker::Progress)
            })
            .collect(),
        ..UiContextMenuProps::default()
    }
}
