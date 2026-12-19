use super::{
    CommandPalette, CommandPaletteRenderer, ComponentAction, DynamicArrayEditor,
    MoleculeVirtualization, StructuredTypedModel, TreeLineStyle, TreeNode, TreeNodeKind, TreeView,
    UiAction, UiActionResult, UiCommonProps, UiNode, UiNodeKind, UiTreeLineStyle, UiTreeNodeKind,
    UiTreeNodeProps, UiTreeProps, VirtualRange, VirtualizationConfig, tree_row_interactive_common,
    trigger_area,
};

impl From<TreeView> for UiNode {
    fn from(value: TreeView) -> Self {
        let model = value.model.clone();
        let range = value.virtual_range_model();
        let interactive = tree_row_interactive_common();
        let mut node = value
            .state
            .node(UiNodeKind::TreeView, value.label)
            .common(interactive.clone())
            .interaction(MoleculeVirtualization::interaction(
                value.state.interaction(),
                range.as_ref(),
            ))
            .tree(tree_props(model, value.items, range.as_ref(), interactive));
        if !value.model.font_role.is_empty() {
            node = node.font_role(value.model.font_role);
        }
        if !value.model.theme_id.is_empty() {
            node = node.theme_id(value.model.theme_id);
        }
        for child in value.children {
            node = node.child(child);
        }
        node
    }
}

impl From<CommandPalette> for UiNode {
    fn from(value: CommandPalette) -> Self {
        CommandPaletteRenderer::render(value)
    }
}

impl From<DynamicArrayEditor> for UiNode {
    fn from(value: DynamicArrayEditor) -> Self {
        structured_node(
            value
                .state
                .node(UiNodeKind::DynamicArrayEditor, value.label),
            value.children,
        )
    }
}

pub(super) fn structured_node(mut node: UiNode, children: Vec<UiNode>) -> UiNode {
    for child in children {
        node = node.child(child);
    }
    node
}

pub(super) fn tree_props(
    model: StructuredTypedModel,
    items: Vec<TreeNode>,
    range: Option<&VirtualRange>,
    interactive: UiCommonProps,
) -> UiTreeProps {
    UiTreeProps {
        active_id: model.active_id,
        hovered_id: model.hovered_id,
        line_display: model.line_display,
        line_style: tree_line_style(model.line_style),
        line_width: model.line_width,
        icons_visible: model.icons_visible,
        directory_icon: model.directory_icon,
        file_icon: model.file_icon,
        font_role: model.font_role,
        theme_id: model.theme_id,
        empty_area_context_menu: model.empty_area_context_menu,
        default_open: model.default_open,
        toggle_icon: model.toggle_icon,
        toggle_trigger_area: trigger_area(model.toggle_trigger_area),
        row_cursor: interactive.cursor,
        row_hover_border: interactive.hover_border,
        nodes: MoleculeVirtualization::slice_by_range(items, range)
            .into_iter()
            .map(tree_node_props)
            .collect(),
    }
}

pub(super) fn tree_node_props(node: TreeNode) -> UiTreeNodeProps {
    UiTreeNodeProps::new(
        node.id,
        node.label,
        node.depth,
        match node.kind {
            TreeNodeKind::File => UiTreeNodeKind::File,
            TreeNodeKind::Directory => UiTreeNodeKind::Directory,
        },
    )
    .expanded(node.expanded)
    .selected(node.selected)
    .active(node.active)
    .icon(node.icon)
}

pub(super) fn tree_line_style(value: TreeLineStyle) -> UiTreeLineStyle {
    match value {
        TreeLineStyle::Solid => UiTreeLineStyle::Solid,
        TreeLineStyle::Dotted => UiTreeLineStyle::Dotted,
        TreeLineStyle::Dashed => UiTreeLineStyle::Dashed,
    }
}

impl ComponentAction for TreeView {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        if !matches!(action, UiAction::Press { .. }) {
            return self.state.apply_action(action, false);
        }
        let before = self.state.interaction();
        if action.target() != &self.state.state_id || self.state.disabled {
            return UiActionResult::ignored(self.state.state_id.clone(), before);
        }
        self.state.open = !self.state.open;
        UiActionResult::handled(
            self.state.state_id.clone(),
            action,
            before,
            self.state.interaction(),
        )
    }
}

impl TreeView {
    #[must_use]
    pub fn virtualization(mut self, value: VirtualizationConfig) -> Self {
        self.model.virtualization = Some(value);
        self
    }

    #[must_use]
    pub fn virtual_range_model(&self) -> Option<VirtualRange> {
        MoleculeVirtualization::range(&self.model.virtualization, self.items.len())
    }
}

impl CommandPalette {
    #[must_use]
    pub fn virtual_range_model(&self) -> Option<VirtualRange> {
        self.command_virtual_range_model()
    }
}

impl ComponentAction for CommandPalette {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        self.state.apply_action(action, false)
    }
}

impl ComponentAction for DynamicArrayEditor {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        self.state.apply_action(action, false)
    }
}
