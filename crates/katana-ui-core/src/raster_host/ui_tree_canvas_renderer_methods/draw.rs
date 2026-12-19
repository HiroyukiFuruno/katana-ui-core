use super::{
    Canvas, TEXT_HEIGHT, UiNode, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeRenderArea,
    UiTreeSettingsContext, UiVisualRole, absolute_child_rect, dimension_px, is_absolute,
    is_outside_vertical_viewport, measured_node_height, remaining_width, stack_frame_height,
};

impl UiTreeCanvasRenderer {
    pub(super) fn draw_container_child(
        &self,
        canvas: &mut Canvas,
        child: &UiNode,
        child_x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let height =
            self.measured_scroll_node_height(child, self.text_context(palette), child_x, area);
        if is_outside_vertical_viewport(*y, height, area) {
            *y = y.saturating_add(height);
            return;
        }
        self.render_node(canvas, child, child_x, y, area, palette);
    }

    pub(super) fn hover_surface_height(
        &self,
        node: &UiNode,
        x: usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> usize {
        let requested_height = dimension_px(&node.props().common.height);
        if requested_height > 0 {
            return requested_height;
        }
        if node.props().visual_role != UiVisualRole::HoverSurface {
            return TEXT_HEIGHT;
        }
        measured_node_height(node, self.text_context(palette), x, area)
    }

    pub(in super::super) fn draw_overlay_stack(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let frame_top = *y;
        let frame_width = remaining_width(area, x);
        let frame_height = stack_frame_height(node).max(TEXT_HEIGHT);
        let visible_top = frame_top.max(area.y);
        let visible_bottom = frame_top
            .saturating_add(frame_height)
            .min(area.y.saturating_add(area.height));
        let visible_height = visible_bottom.saturating_sub(visible_top);
        if visible_height == 0 {
            *y = frame_top.saturating_add(frame_height);
            return;
        }
        let scroll_y = area.scroll_y.round().max(0.0) as usize;
        canvas.with_clip(x, visible_top, frame_width, visible_height, &mut |canvas| {
            if matches!(
                node.props().visual_role,
                UiVisualRole::MediaFrame | UiVisualRole::ExportMediaFrame
            ) {
                canvas.fill_rect(x, frame_top, frame_width, frame_height, palette.background);
            }
            let stack_area = UiTreeRenderArea {
                x,
                y: frame_top,
                width: frame_width,
                height: visible_height,
                scroll_y: area.scroll_y,
            };
            for child in node.children().iter().filter(|child| !is_absolute(child)) {
                let mut child_y = frame_top;
                self.render_node(canvas, child, x, &mut child_y, stack_area, palette);
            }
            for child in node.children().iter().filter(|child| is_absolute(child)) {
                let rect = absolute_child_rect(x, frame_top, frame_width, frame_height, child);
                let Some(child_y) = rect.y.checked_sub(scroll_y) else {
                    continue;
                };
                let mut child_y = child_y;
                self.render_node(canvas, child, rect.x, &mut child_y, stack_area, palette);
            }
        });
        *y = frame_top.saturating_add(frame_height);
    }

    pub(in super::super) fn settings_context(
        &self,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> UiTreeSettingsContext<'_> {
        UiTreeSettingsContext {
            renderer: self,
            text: &self.text,
            area,
            palette,
        }
    }
}
