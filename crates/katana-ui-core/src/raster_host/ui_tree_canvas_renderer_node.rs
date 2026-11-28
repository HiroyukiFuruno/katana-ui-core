use super::{
    Canvas, UiTreeCanvasPalette, UiTreeCanvasRenderer, UiTreeChoiceControlRenderer,
    UiTreeContextMenuRenderer, UiTreeControlRenderer, UiTreeGridRenderer, UiTreeLayoutRenderer,
    UiTreeProgressRenderer, UiTreeRenderArea, UiTreeSettingsRenderer, UiTreeTextContext,
    UiTreeTextRenderer, UiTreeViewRenderer, dimension_px, draw_hover_background,
    is_outside_vertical_viewport, remaining_width, ui_tree_canvas_scroll,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind};

impl UiTreeCanvasRenderer {
    pub(in crate::raster_host) fn render_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let start_y = *y;
        let requested_height = dimension_px(&node.props().common.height);
        if requested_height > 0 && is_outside_vertical_viewport(*y, requested_height, area) {
            *y = start_y.saturating_add(requested_height);
            return;
        }
        draw_hover_background(canvas, node, x, *y, area, palette);
        self.render_node_contents(canvas, node, x, y, area, palette, requested_height, start_y);
        if requested_height > 0 {
            *y = start_y.saturating_add(requested_height);
        }
    }

    fn render_node_contents(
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
        if self.render_layout_node(canvas, node, x, y, area, palette)
            || self.render_control_node(canvas, node, x, y, area, palette)
        {
            return;
        }
        self.render_remaining_node(canvas, node, x, y, area, palette, requested_height, start_y);
    }

    fn render_layout_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> bool {
        match node.kind() {
            UiNodeKind::TreeView => {
                UiTreeViewRenderer::draw(canvas, &self.text, node, x, y, area, palette)
            }
            UiNodeKind::Row => {
                UiTreeLayoutRenderer::draw_row(self, canvas, node, x, y, area, palette)
            }
            UiNodeKind::Accordion => self.draw_accordion(canvas, node, x, y, area, palette),
            _ => return false,
        }
        true
    }

    fn render_control_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> bool {
        match node.kind() {
            UiNodeKind::Checkbox => {
                UiTreeControlRenderer::draw_checkbox(canvas, &self.text, node, x, y, palette)
            }
            UiNodeKind::Radio => {
                UiTreeChoiceControlRenderer::draw_radio(canvas, &self.text, node, x, y, palette)
            }
            UiNodeKind::ColorSwatch => UiTreeChoiceControlRenderer::draw_color_swatch(
                canvas, &self.text, node, x, y, palette,
            ),
            UiNodeKind::SlideControl => UiTreeChoiceControlRenderer::draw_slide_control(
                canvas, &self.text, node, x, y, palette,
            ),
            UiNodeKind::Toggle => {
                UiTreeControlRenderer::draw_toggle(canvas, &self.text, node, x, y, palette, false)
            }
            UiNodeKind::Input | UiNodeKind::TextArea | UiNodeKind::SearchBox => {
                UiTreeControlRenderer::draw_text_entry(
                    canvas, &self.text, node, x, y, palette, false,
                )
            }
            UiNodeKind::SelectBox | UiNodeKind::ComboBox => {
                UiTreeControlRenderer::draw_select(canvas, &self.text, node, x, y, palette, false)
            }
            UiNodeKind::Divider => {
                UiTreeControlRenderer::draw_divider(canvas, node, x, y, area, palette)
            }
            UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => {
                UiTreeControlRenderer::draw_button(canvas, &self.text, node, x, y, palette)
            }
            UiNodeKind::Spinner | UiNodeKind::LoadingDots => {
                UiTreeControlRenderer::draw_loading(canvas, &self.text, node, x, y, palette)
            }
            UiNodeKind::ProgressBar => UiTreeProgressRenderer::draw(canvas, node, x, y, palette),
            UiNodeKind::Grid => {
                UiTreeGridRenderer::draw(canvas, &self.text, node, x, y, area, palette)
            }
            _ => return false,
        }
        true
    }

    fn render_remaining_node(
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

    fn draw_text_node(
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
        let text_context = UiTreeTextContext {
            text: &self.document_text,
            export_text: &self.export_text,
            code_text: &self.code_text,
            palette,
            typography: self.typography,
        };
        if requested_height == 0 {
            UiTreeTextRenderer::draw_node(canvas, text_context, node, x, y, area);
            return;
        }
        canvas.with_clip(
            x,
            start_y,
            remaining_width(area, x),
            requested_height,
            &mut |canvas| {
                UiTreeTextRenderer::draw_node(canvas, text_context, node, x, y, area);
            },
        );
    }
}
