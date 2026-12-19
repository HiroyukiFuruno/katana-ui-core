use super::{
    UI_TASK_SET_STATE_ACTION_ID, UI_TASK_TOGGLE_ACTION_ID, UiContextMenuItem, UiHostActionPayload,
    UiHostActionPlan, UiHostActionSpec, UiNode, UiTaskControlAction, UiTaskControlMenuItem,
    UiTaskControlStateAction, UiTaskControlTarget, UiTaskMarker, find_node,
    task_menu_items_from_node,
};

impl UiTaskMarker {
    pub const ALL: [Self; 4] = [Self::Empty, Self::Done, Self::Progress, Self::Blocked];

    #[must_use]
    pub fn from_marker(value: &str) -> Option<Self> {
        match value {
            "[ ]" => Some(Self::Empty),
            "[x]" | "[X]" => Some(Self::Done),
            "[/]" => Some(Self::Progress),
            "[-]" => Some(Self::Blocked),
            _ => None,
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Empty => "[ ]",
            Self::Done => "[x]",
            Self::Progress => "[/]",
            Self::Blocked => "[-]",
        }
    }

    #[must_use]
    pub const fn context_menu_item_id(self) -> &'static str {
        match self {
            Self::Empty => "ui.task.state.empty",
            Self::Done => "ui.task.state.done",
            Self::Progress => "ui.task.state.progress",
            Self::Blocked => "ui.task.state.blocked",
        }
    }

    #[must_use]
    pub fn from_context_menu_item_id(value: &str) -> Option<Self> {
        match value {
            "ui.task.state.empty" => Some(Self::Empty),
            "ui.task.state.done" => Some(Self::Done),
            "ui.task.state.progress" => Some(Self::Progress),
            "ui.task.state.blocked" => Some(Self::Blocked),
            _ => None,
        }
    }
}

impl UiHostActionPlan {
    #[must_use]
    pub fn task_control_target(&self) -> Option<UiTaskControlTarget> {
        UiTaskControlTarget::from_plan(self)
    }

    #[must_use]
    pub fn task_control_action(&self, current_marker: &str) -> Option<UiTaskControlAction> {
        UiTaskControlAction::from_plan(self, current_marker)
    }

    #[must_use]
    pub fn task_control_action_from_root(&self, root: &UiNode) -> Option<UiTaskControlAction> {
        UiTaskControlAction::from_plan_root(self, root)
    }

    #[must_use]
    pub fn task_control_state_action(&self) -> Option<UiTaskControlStateAction> {
        UiTaskControlStateAction::from_plan(self)
    }
}

impl UiTaskControlTarget {
    pub(super) fn from_plan(plan: &UiHostActionPlan) -> Option<Self> {
        if plan.action_id != UI_TASK_TOGGLE_ACTION_ID {
            return None;
        }
        let UiHostActionPayload::TaskControl(payload) = &plan.typed_payload else {
            return None;
        };
        Some(Self {
            node_id: payload.node_id.clone(),
            row_index: payload.row_index,
            state_id: payload.state_id.clone(),
        })
    }
}

impl UiTaskControlAction {
    pub(super) fn from_plan(plan: &UiHostActionPlan, current_marker: &str) -> Option<Self> {
        let target = UiTaskControlTarget::from_plan(plan)?;
        Self::from_target(target, current_marker, Vec::new())
    }

    pub(super) fn from_plan_root(plan: &UiHostActionPlan, root: &UiNode) -> Option<Self> {
        let target = UiTaskControlTarget::from_plan(plan)?;
        let target_node = find_node(root, plan.target.as_str())?;
        let current_marker = task_marker_value(target_node)?;
        let menu_items = task_menu_items_from_node(target_node);
        Self::from_target(target, current_marker, menu_items)
    }

    pub(super) fn from_target(
        target: UiTaskControlTarget,
        current_marker: &str,
        menu_items: Vec<UiTaskControlMenuItem>,
    ) -> Option<Self> {
        Some(Self {
            node_id: target.node_id,
            row_index: target.row_index,
            current_marker: UiTaskMarker::from_marker(current_marker)?,
            state_id: target.state_id,
            menu_items,
        })
    }
}

impl UiTaskControlStateAction {
    pub(super) fn from_plan(plan: &UiHostActionPlan) -> Option<Self> {
        if plan.action_id != UI_TASK_SET_STATE_ACTION_ID {
            return None;
        }
        let UiHostActionPayload::TaskControlState(payload) = &plan.typed_payload else {
            return None;
        };
        Some(Self {
            node_id: payload.node_id.clone(),
            row_index: payload.row_index,
            state_id: payload.state_id.clone(),
            marker: UiTaskMarker::from_marker(&payload.marker)?,
        })
    }
}

pub(super) fn task_marker_from_host_action(
    item: &UiContextMenuItem,
) -> Option<(UiTaskMarker, UiHostActionSpec)> {
    let action = item.host_action.as_ref()?;
    if action.action_id != UI_TASK_SET_STATE_ACTION_ID {
        return None;
    }
    let UiHostActionPayload::TaskControlState(payload) = &action.typed_payload else {
        return None;
    };
    Some((UiTaskMarker::from_marker(&payload.marker)?, action.clone()))
}

pub(super) fn task_marker_value(node: &UiNode) -> Option<&str> {
    let value = node.props().interaction.value.as_str();
    if UiTaskMarker::from_marker(value).is_some() {
        return Some(value);
    }
    node.children().iter().find_map(task_marker_value)
}
