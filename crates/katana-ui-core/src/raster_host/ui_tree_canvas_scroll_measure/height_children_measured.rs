use super::{
    ContainerPadding, INDENT, NODE_GAP, TEXT_HEIGHT, UiNode, UiNodeKind, UiTreeRenderArea,
    UiTreeTextContext, UiTreeTextMetrics, UiTreeTextRenderer, UiVisualRole, child_container_x,
    child_render_area, container_gap, dimension_px, entry_dimensions, has_absolute_child,
    logical_image_height, tree_view_height,
};

pub(in super::super) fn can_render_children_incrementally(node: &UiNode) -> bool {
    is_layout_container(node)
        && node.props().visual_role != UiVisualRole::HoverSurface
        && !has_absolute_child(node)
}

pub(in super::super) fn measured_node_height(
    node: &UiNode,
    text_context: UiTreeTextContext<'_>,
    x: usize,
    area: UiTreeRenderArea,
) -> usize {
    let requested = dimension_px(&node.props().common.height);
    if requested > 0 {
        return requested;
    }
    if node.kind() == UiNodeKind::ProgressBar {
        return super::super::ui_tree_canvas_progress::progress_dimensions(node).1;
    }
    measured_auto_node_height(node, text_context, x, area)
}

pub(super) fn measured_auto_node_height(
    node: &UiNode,
    text_context: UiTreeTextContext<'_>,
    x: usize,
    area: UiTreeRenderArea,
) -> usize {
    match node.kind() {
        UiNodeKind::TreeView => tree_view_height(node),
        UiNodeKind::Row => node
            .children()
            .iter()
            .map(|child| measured_node_height(child, text_context, x, area))
            .max()
            .unwrap_or(TEXT_HEIGHT),
        UiNodeKind::ScrollArea => node.props().scroll_area.viewport_height as usize,
        UiNodeKind::Grid => grid_height(node),
        UiNodeKind::ImageSurface => {
            let image = &node.props().image_surface;
            logical_image_height(image)
        }
        UiNodeKind::Accordion => accordion_height(node, text_context, x, area),
        UiNodeKind::Text => UiTreeTextRenderer::measure_node_height(text_context, node, x, area),
        UiNodeKind::Checkbox
        | UiNodeKind::Toggle
        | UiNodeKind::Input
        | UiNodeKind::TextArea
        | UiNodeKind::SearchBox
        | UiNodeKind::SelectBox
        | UiNodeKind::ComboBox
        | UiNodeKind::Button
        | UiNodeKind::TextButton
        | UiNodeKind::IconTextButton
        | UiNodeKind::Spinner
        | UiNodeKind::LoadingDots
        | UiNodeKind::Divider => control_height(node),
        _ => container_height(node, text_context, x, area),
    }
}

pub(super) fn control_height(node: &UiNode) -> usize {
    if matches!(
        node.kind(),
        UiNodeKind::Input
            | UiNodeKind::TextArea
            | UiNodeKind::SearchBox
            | UiNodeKind::SelectBox
            | UiNodeKind::ComboBox
    ) {
        entry_dimensions(node).2
    } else {
        TEXT_HEIGHT
    }
}

pub(super) fn accordion_height(
    node: &UiNode,
    text_context: UiTreeTextContext<'_>,
    x: usize,
    area: UiTreeRenderArea,
) -> usize {
    let document_accordion = node.props().text.role == "html-accordion";
    let mut height =
        UiTreeTextMetrics::for_node_with_typography(node, text_context.typography).line_height;
    if node.props().interaction.open {
        let child_x = if document_accordion {
            x
        } else {
            x.saturating_add(INDENT)
        };
        height = height.saturating_add(
            node.children()
                .iter()
                .map(|child| measured_node_height(child, text_context, child_x, area))
                .sum(),
        );
        if !document_accordion {
            height = height.saturating_add(NODE_GAP);
        }
    }
    height
}

pub(super) fn container_height(
    node: &UiNode,
    text_context: UiTreeTextContext<'_>,
    x: usize,
    area: UiTreeRenderArea,
) -> usize {
    let mut height = 0usize;
    if !node.props().label.trim().is_empty() && !is_layout_container(node) {
        height = height.saturating_add(TEXT_HEIGHT);
    }
    height
        .saturating_add(dimension_px(&node.props().common.padding.top))
        .saturating_add(children_height(node, text_context, x, area))
        .saturating_add(dimension_px(&node.props().common.padding.bottom))
}

pub(super) fn grid_height(node: &UiNode) -> usize {
    let grid = &node.props().grid;
    let height = if grid.viewport.height > 0 {
        grid.viewport.height
    } else {
        grid.total_height
    };
    usize::try_from(height).unwrap_or(usize::MAX)
}

pub(super) fn children_height(
    node: &UiNode,
    text_context: UiTreeTextContext<'_>,
    x: usize,
    area: UiTreeRenderArea,
) -> usize {
    let gap = container_gap(node);
    let child_count = node.children().len();
    let padding = ContainerPadding::from_node(node);
    let child_x = child_container_x(node, x).saturating_add(padding.left);
    let child_area = child_render_area(area, node, child_x, padding);
    let content_height: usize = node
        .children()
        .iter()
        .map(|child| measured_node_height(child, text_context, child_x, child_area))
        .sum();
    content_height.saturating_add(child_count.saturating_sub(1).saturating_mul(gap))
}

pub(super) fn is_layout_container(node: &UiNode) -> bool {
    matches!(
        node.kind(),
        UiNodeKind::AlignCenter | UiNodeKind::AlignNode | UiNodeKind::Column | UiNodeKind::Stack
    )
}
