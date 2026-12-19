use super::{
    UI_TASK_SET_STATE_ACTION_ID, UI_TASK_TOGGLE_ACTION_ID, UiContextMenuItem, UiHostActionPayload,
    UiHostActionPlan, UiHostActionSpec, UiNode, UiTaskControlAction, UiTaskControlMenuItem,
    UiTaskControlStateAction, UiTaskControlTarget, UiTaskMarker,
};

fn task_menu_items(items: &[UiContextMenuItem]) -> Vec<UiTaskControlMenuItem> {
    items
        .iter()
        .filter_map(|item| {
            let (marker, host_action) = task_marker_from_host_action(item).map_or_else(
                || UiTaskMarker::from_context_menu_item_id(&item.id).map(|marker| (marker, None)),
                |(marker, action)| Some((marker, Some(action))),
            )?;
            Some(UiTaskControlMenuItem {
                item_id: item.id.clone(),
                marker,
                label: item.label.clone(),
                checked: item.checked,
                host_action,
            })
        })
        .collect()
}

fn task_menu_items_from_node(node: &UiNode) -> Vec<UiTaskControlMenuItem> {
    let items = task_menu_items(&node.props().context_menu.items);
    if !items.is_empty() {
        return items;
    }
    node.children()
        .iter()
        .find_map(|child| {
            let items = task_menu_items_from_node(child);
            (!items.is_empty()).then_some(items)
        })
        .unwrap_or_default()
}

fn find_node<'a>(node: &'a UiNode, node_id: &str) -> Option<&'a UiNode> {
    if node.id().as_str() == node_id {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_node(child, node_id))
}

#[cfg(test)]
#[path = "host_action_task/tests.rs"]
mod tests;

#[path = "host_action_task/task_ui_action.rs"]
mod task_ui_action;
use task_ui_action::task_marker_from_host_action;
