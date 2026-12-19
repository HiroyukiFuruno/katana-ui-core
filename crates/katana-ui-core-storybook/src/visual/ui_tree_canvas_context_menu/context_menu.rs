use super::{
    ContextMenuRect, ITEM_HEIGHT, UiContextMenuAnchor, UiHostActionPlan, UiNode, UiNodeKind,
    UiTreeContextMenuRenderer,
};

impl UiTreeContextMenuRenderer {
    pub(in super::super) fn host_action_at(
        node: &UiNode,
        x: f32,
        y: f32,
    ) -> Option<UiHostActionPlan> {
        let (context_node, index, item) = Self::item_at(node, x, y)?;
        UiHostActionPlan::from_context_menu_item(
            context_node.id().clone(),
            item,
            node_enabled(context_node),
            &[index],
        )
    }

    pub(in super::super) fn item_center_for_id(node: &UiNode, item_id: &str) -> Option<(f32, f32)> {
        let context_node = find_context_menu(node)?;
        let rect = ContextMenuRect::from_node(context_node);
        let index = context_node
            .props()
            .context_menu
            .items
            .iter()
            .position(|item| item.id == item_id)?;
        let x = rect.x + rect.width / 2;
        let y = rect.y + index * ITEM_HEIGHT + ITEM_HEIGHT / 2;
        Some((x as f32, y as f32))
    }
}

impl ContextMenuRect {
    pub(super) fn from_node(node: &UiNode) -> Self {
        let props = &node.props().context_menu;
        let (x, y) = match props.anchor {
            UiContextMenuAnchor::Pointer { x, y } => (non_negative(x), non_negative(y)),
            UiContextMenuAnchor::VirtualRect(rect) => (non_negative(rect.x), non_negative(rect.y)),
            UiContextMenuAnchor::NodeId(_) => (0, 0),
        };
        let item_height = props.items.len().saturating_mul(ITEM_HEIGHT);
        let max_height = props.max_height as usize;
        Self {
            x,
            y,
            width: props.min_width as usize,
            height: item_height.min(max_height).max(ITEM_HEIGHT),
        }
    }

    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x as f32
            && x <= self.x.saturating_add(self.width) as f32
            && y >= self.y as f32
            && y < self.y.saturating_add(self.height) as f32
    }
}

pub(super) fn find_context_menu(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == UiNodeKind::ContextMenu {
        return Some(node);
    }
    node.children().iter().find_map(find_context_menu)
}

pub(super) fn node_enabled(node: &UiNode) -> bool {
    !node.props().disabled && !node.props().common.disabled
}

pub(super) fn non_negative(value: i32) -> usize {
    value.max(0) as usize
}
