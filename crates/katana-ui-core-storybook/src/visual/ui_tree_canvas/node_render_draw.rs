use super::{
    Canvas, DOCUMENT_BODY_FONT_ROLE, DOCUMENT_EXPORT_BODY_FONT_ROLE, MeasuredNodeHeightCache,
    TextRenderer, ThemeSnapshot, UiCoreFacade, UiNode, UiNodeKind, UiTreeCanvasPalette,
    UiTreeCanvasRenderer, UiTreeChoiceControlRenderer, UiTreeContextMenuRenderer,
    UiTreeControlRenderer, UiTreeDocumentTypography, UiTreeLayoutRenderer, UiTreeRenderArea,
    UiTreeSettingsRenderer, UiTreeViewRenderer, draw_hover_background, render_origin_y,
    ui_tree_canvas_scroll, visible_node_height,
};

impl UiTreeCanvasRenderer {
    #[must_use]
    pub fn new(theme: ThemeSnapshot) -> Self {
        let facade = UiCoreFacade::new(theme.clone());
        Self {
            palette: UiTreeCanvasPalette::from_theme(&theme),
            text: TextRenderer::load(&facade, facade.default_font_role()),
            document_text: TextRenderer::load(&facade, DOCUMENT_BODY_FONT_ROLE),
            export_text: TextRenderer::load(&facade, DOCUMENT_EXPORT_BODY_FONT_ROLE),
            code_text: TextRenderer::load(&facade, "code"),
            typography: UiTreeDocumentTypography::from_theme(&theme),
            scroll_height_cache: std::cell::RefCell::new(MeasuredNodeHeightCache::default()),
        }
    }

    pub fn render(&self, canvas: &mut Canvas, root: &UiNode, area: UiTreeRenderArea) {
        canvas.with_clip(area.x, area.y, area.width, area.height, &mut |canvas| {
            let mut y = render_origin_y(root, area);
            self.render_node(canvas, root, area.x, &mut y, area, self.palette);
        });
    }

    pub(in super::super) fn render_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) {
        let start_y = *y;
        let Some(requested_height) = visible_node_height(node, y, area) else {
            return;
        };
        draw_hover_background(canvas, node, x, *y, area, palette);
        if !self.try_draw_control_node(canvas, node, x, y, palette)
            && !self.try_draw_settings_node(canvas, node, x, y, area, palette)
        {
            match node.kind() {
                UiNodeKind::TreeView => {
                    UiTreeViewRenderer::draw(canvas, &self.text, node, x, y, area, palette)
                }
                UiNodeKind::Row => {
                    UiTreeLayoutRenderer::draw_row(self, canvas, node, x, y, area, palette)
                }
                UiNodeKind::Accordion => self.draw_accordion(canvas, node, x, y, area, palette),
                UiNodeKind::ContextMenu => {
                    UiTreeContextMenuRenderer::draw(canvas, &self.text, node, y, palette);
                }
                UiNodeKind::Divider => {
                    UiTreeControlRenderer::draw_divider(canvas, node, x, y, area, palette)
                }
                UiNodeKind::ImageSurface => self.draw_image(canvas, node, x, y, area, palette),
                UiNodeKind::Button | UiNodeKind::TextButton | UiNodeKind::IconTextButton => {
                    UiTreeControlRenderer::draw_button(canvas, &self.text, node, x, y, palette);
                }
                UiNodeKind::Spinner | UiNodeKind::LoadingDots => {
                    UiTreeControlRenderer::draw_loading(canvas, &self.text, node, x, y, palette);
                }
                UiNodeKind::ScrollArea => {
                    ui_tree_canvas_scroll::draw_scroll_area(
                        self, canvas, node, x, y, area, palette,
                    );
                }
                UiNodeKind::Text => self.draw_text_node_with_height(
                    canvas,
                    node,
                    x,
                    y,
                    area,
                    palette,
                    requested_height,
                ),
                _ => self.draw_container(canvas, node, x, y, area, palette),
            }
        }
        if requested_height > 0 {
            *y = start_y.saturating_add(requested_height);
        }
    }

    pub(super) fn try_draw_settings_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
        area: UiTreeRenderArea,
        palette: UiTreeCanvasPalette,
    ) -> bool {
        match node.kind() {
            UiNodeKind::SettingsList => UiTreeSettingsRenderer::draw_settings_list(
                canvas,
                self.settings_context(area, palette),
                node,
                x,
                y,
            ),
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
            _ => return false,
        }
        true
    }

    pub(super) fn try_draw_control_node(
        &self,
        canvas: &mut Canvas,
        node: &UiNode,
        x: usize,
        y: &mut usize,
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
                );
            }
            UiNodeKind::SelectBox | UiNodeKind::ComboBox => {
                UiTreeControlRenderer::draw_select(canvas, &self.text, node, x, y, palette, false);
            }
            _ => return false,
        }
        true
    }
}
