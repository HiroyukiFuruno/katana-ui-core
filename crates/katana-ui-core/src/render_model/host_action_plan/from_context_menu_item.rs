use super::{
    UiContextMenuItem, UiContextMenuItemKind, UiHostActionKind, UiHostActionPayload,
    UiHostActionPlan, UiHostActionSpec, UiNode, UiNodeId, UiNodeKind, UiTree, UiTreeNodeKind,
    UiTreeRowActionKind, child_path, context_menu_host_action_kind,
    context_menu_item_allows_child_dispatch, context_menu_kind_name, is_button_like, node_enabled,
};

impl UiHostActionPlan {
    #[must_use]
    pub fn from_context_menu_item(
        target: UiNodeId,
        item: &UiContextMenuItem,
        item_enabled: bool,
        path: &[usize],
    ) -> Option<Self> {
        if !context_menu_item_dispatches_host_action(item.kind) {
            return None;
        }
        if let Some(action) = &item.host_action {
            let mut spec = action.clone();
            spec.enabled = spec.enabled && item_enabled;
            return Some(Self::new(target, spec));
        }
        Some(Self {
            target,
            action_id: item.id.clone(),
            label: item.label.clone(),
            kind: context_menu_host_action_kind(item.kind),
            enabled: item_enabled,
            payload: context_menu_item_payload(path, item.kind),
            typed_payload: UiHostActionPayload::None,
        })
    }

    #[must_use]
    pub fn collect_from_tree(tree: &UiTree) -> Vec<Self> {
        Self::collect_from_root(tree.root())
    }

    #[must_use]
    pub fn collect_from_root(root: &UiNode) -> Vec<Self> {
        let mut plans = Vec::new();
        Self::collect_node(root, &mut plans);
        plans
    }

    #[must_use]
    pub fn collect_from_node(node: &UiNode) -> Vec<Self> {
        let mut plans = Vec::new();
        Self::push_node_actions(node, &mut plans);
        plans
    }

    pub(super) fn collect_node(node: &UiNode, plans: &mut Vec<Self>) {
        Self::push_node_actions(node, plans);
        for child in node.children() {
            Self::collect_node(child, plans);
        }
    }

    pub(super) fn push_node_actions(node: &UiNode, plans: &mut Vec<Self>) {
        Self::push_explicit_actions(node, plans);
        Self::push_button_command(node, plans);
        Self::push_text_entry_icon_buttons(node, plans);
        Self::push_text_links(node, plans);
        Self::push_accordion_toggle(node, plans);
        Self::push_tree_row_actions(node, plans);
        Self::push_image_highlights(node, plans);
        Self::push_context_menu_items(node, plans);
    }

    pub(super) fn push_explicit_actions(node: &UiNode, plans: &mut Vec<Self>) {
        let node_enabled = node_enabled(node);
        for action in &node.props().common.host_actions {
            let mut spec = action.clone();
            spec.enabled = spec.enabled && node_enabled;
            plans.push(Self::new(node.id().clone(), spec));
        }
    }

    pub(super) fn push_button_command(node: &UiNode, plans: &mut Vec<Self>) {
        if !is_button_like(node.kind()) || node.props().button.command.trim().is_empty() {
            return;
        }
        plans.push(Self {
            target: node.id().clone(),
            action_id: node.props().button.command.clone(),
            label: node.props().label.clone(),
            kind: UiHostActionKind::Command,
            enabled: node_enabled(node),
            payload: String::new(),
            typed_payload: UiHostActionPayload::None,
        });
    }

    pub(super) fn push_tree_row_actions(node: &UiNode, plans: &mut Vec<Self>) {
        if node.kind() != UiNodeKind::TreeView {
            return;
        }
        for tree_node in &node.props().tree.nodes {
            let action_kind = match tree_node.kind {
                UiTreeNodeKind::Directory => UiTreeRowActionKind::Toggle,
                UiTreeNodeKind::File => UiTreeRowActionKind::Select,
            };
            plans.push(Self::new(
                node.id().clone(),
                UiHostActionSpec::tree_row(&tree_node.label, &tree_node.id, action_kind),
            ));
        }
    }

    pub(super) fn push_context_menu_items(node: &UiNode, plans: &mut Vec<Self>) {
        if node.kind() != UiNodeKind::ContextMenu {
            return;
        }
        push_context_menu_item_plans(
            node,
            &node.props().context_menu.items,
            node_enabled(node),
            &[],
            plans,
        );
    }
}

pub(super) fn push_context_menu_item_plans(
    node: &UiNode,
    items: &[UiContextMenuItem],
    parent_enabled: bool,
    parent_path: &[usize],
    plans: &mut Vec<UiHostActionPlan>,
) {
    for (index, item) in items.iter().enumerate() {
        let path = child_path(parent_path, index);
        let item_enabled = parent_enabled && !item.disabled;
        if let Some(plan) =
            UiHostActionPlan::from_context_menu_item(node.id().clone(), item, item_enabled, &path)
        {
            plans.push(plan);
        }
        if context_menu_item_allows_child_dispatch(item.kind) {
            push_context_menu_item_plans(node, &item.children, item_enabled, &path, plans);
        }
    }
}

pub(super) fn context_menu_item_dispatches_host_action(kind: UiContextMenuItemKind) -> bool {
    matches!(
        kind,
        UiContextMenuItemKind::Action
            | UiContextMenuItemKind::Toggle
            | UiContextMenuItemKind::Radio
    )
}

pub(super) fn context_menu_item_payload(path: &[usize], kind: UiContextMenuItemKind) -> String {
    format!(
        "path={} kind={}",
        path.iter()
            .map(|index| index.to_string())
            .collect::<Vec<_>>()
            .join("/"),
        context_menu_kind_name(kind)
    )
}
