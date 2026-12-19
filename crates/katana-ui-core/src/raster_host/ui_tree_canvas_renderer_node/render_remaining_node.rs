use super::{
    Canvas, UiNode, UiNodeKind, UiTreeCanvasPalette, UiTreeCanvasRenderer,
    UiTreeContextMenuRenderer, UiTreeRenderArea, UiTreeSettingsRenderer, ui_tree_canvas_scroll,
};

impl UiTreeCanvasRenderer {
    pub(super) fn render_remaining_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
        requested_height: usize,
        start_y: usize,
    ) {
        match node.kind() {
            UiNodeKind::SettingsList => UiTreeSettingsRenderer::draw_settings_list(
                canvas,
                self.settings_context(area, palette),
                node,
                x,
                y,
            ),
            UiNodeKind::ContextMenu => {
                UiTreeContextMenuRenderer::draw(canvas, &self.text, node, y, palette)
            }
            UiNodeKind::Panel => UiTreeSettingsRenderer::draw_panel(
                canvas,
                self.settings_context(area, palette),
                node,
                x,
                y,
            ),
            UiNodeKind::FormField => UiTreeSettingsRenderer::draw_form_field(
                canvas,
                self.settings_context(area, palette),
                node,
                x,
                y,
            ),
            UiNodeKind::ImageSurface => self.draw_image(canvas, node, x, y, area, palette),
            UiNodeKind::ScrollArea => {
                ui_tree_canvas_scroll::draw_scroll_area(self, canvas, node, x, y, area, palette)
            }
            UiNodeKind::Text => {
                self.draw_text_node(canvas, node, x, y, area, palette, requested_height, start_y)
            }
            _ => self.draw_container(canvas, node, x, y, area, palette),
        }
    }
}
