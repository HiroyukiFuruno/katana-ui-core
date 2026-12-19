use super::canvas::Canvas;
use super::document_typography::UiTreeDocumentTypography as UiTreeDocumentTypographyOverrides;
use super::text::TextRenderer;
use super::ui_tree_canvas_choice_control::UiTreeChoiceControlRenderer;
use super::ui_tree_canvas_context_menu::UiTreeContextMenuRenderer;
use super::ui_tree_canvas_control::UiTreeControlRenderer;
use super::ui_tree_canvas_grid::UiTreeGridRenderer;
use super::ui_tree_canvas_hit_metrics::{
    INDENT, NODE_GAP, TEXT_HEIGHT, absolute_child_rect, has_absolute_child, is_absolute,
    render_origin_y,
};
use super::ui_tree_canvas_layout::UiTreeLayoutRenderer;
use super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::ui_tree_canvas_progress::UiTreeProgressRenderer;
use super::ui_tree_canvas_scroll;
use super::ui_tree_canvas_scroll_height_cache::MeasuredNodeHeightCache;
use super::ui_tree_canvas_settings::{UiTreeSettingsContext, UiTreeSettingsRenderer};
use super::ui_tree_canvas_text::{UiTreeTextContext, UiTreeTextRenderer};
use super::ui_tree_canvas_text_metrics::{UiTreeDocumentTypography, UiTreeTextMetrics};
use super::ui_tree_canvas_tree::UiTreeViewRenderer;
use super::ui_tree_canvas_types::UiTreeRenderArea;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};
use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};
use katana_ui_core::theme::ThemeSnapshot;

#[path = "ui_tree_canvas_geometry.rs"]
mod geometry;
#[path = "ui_tree_canvas_renderer_accordion_cursor.rs"]
mod renderer_accordion_cursor;
#[path = "ui_tree_canvas_renderer_card.rs"]
mod renderer_card;
#[path = "ui_tree_canvas_renderer_config.rs"]
mod renderer_config;
#[path = "ui_tree_canvas_renderer_container_cursor.rs"]
mod renderer_container_cursor;
#[path = "ui_tree_canvas_renderer_cursor.rs"]
mod renderer_cursor;
#[path = "ui_tree_canvas_renderer_methods.rs"]
mod renderer_methods;
#[path = "ui_tree_canvas_renderer_node.rs"]
mod renderer_node;
#[path = "ui_tree_canvas_renderer_row_cursor.rs"]
mod renderer_row_cursor;
#[path = "ui_tree_canvas_renderer_types.rs"]
mod renderer_types;
pub(in crate::raster_host) use geometry::is_outside_vertical_viewport;
use geometry::{
    ContainerPadding, child_container_x, child_render_area, dimension_px, draw_hover_background,
    draw_hover_surface, draw_label, gap_after_child, remaining_width, should_draw_container_label,
    stack_frame_height,
};
pub use renderer_types::UiTreeCanvasRenderer;

const TEXT_SIZE: f32 = 14.0;
const DOCUMENT_BODY_FONT_ROLE: &str = "document-body";
const DOCUMENT_EXPORT_BODY_FONT_ROLE: &str = "document-export-body";

impl UiTreeCanvasRenderer {
    #[must_use]
    pub fn new(theme: ThemeSnapshot) -> Self {
        Self::with_document_typography(theme, UiTreeDocumentTypographyOverrides::default())
    }

    /// Creates a renderer with optional document-role typography overrides.
    #[must_use]
    pub fn with_document_typography(
        theme: ThemeSnapshot,
        document_typography: UiTreeDocumentTypographyOverrides,
    ) -> Self {
        Self::with_text_raster_config_and_document_typography(
            theme,
            PlatformTextRasterConfig::default(),
            PlatformTextFaceSelection::System,
            document_typography,
        )
    }

    #[must_use]
    pub fn with_text_raster_config(
        theme: ThemeSnapshot,
        text_raster_config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
    ) -> Self {
        Self::with_text_raster_config_and_document_typography(
            theme,
            text_raster_config,
            face_selection,
            UiTreeDocumentTypographyOverrides::default(),
        )
    }

    /// Creates a renderer with explicit text-raster and document-role typography settings.
    #[must_use]
    pub fn with_text_raster_config_and_document_typography(
        theme: ThemeSnapshot,
        text_raster_config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
        document_typography: UiTreeDocumentTypographyOverrides,
    ) -> Self {
        let facade = UiCoreFacade::new(theme.clone());
        Self {
            palette: UiTreeCanvasPalette::from_theme(&theme),
            text: TextRenderer::load_with_text_raster_config(
                &facade,
                facade.default_font_role(),
                text_raster_config.clone(),
                face_selection,
            ),
            document_text: TextRenderer::load_with_text_raster_config(
                &facade,
                DOCUMENT_BODY_FONT_ROLE,
                text_raster_config.clone(),
                face_selection,
            ),
            export_text: TextRenderer::load_with_text_raster_config(
                &facade,
                DOCUMENT_EXPORT_BODY_FONT_ROLE,
                text_raster_config.clone(),
                face_selection,
            ),
            code_text: TextRenderer::load_with_text_raster_config(
                &facade,
                "code",
                text_raster_config,
                face_selection,
            ),
            typography: UiTreeDocumentTypography::from_theme_with_document_typography(
                &theme,
                document_typography,
            ),
            scroll_height_cache: std::cell::RefCell::new(MeasuredNodeHeightCache::default()),
        }
    }

    pub fn render(&self, canvas: &mut Canvas, root: &UiNode, area: UiTreeRenderArea) {
        canvas.with_clip(area.x, area.y, area.width, area.height, &mut |canvas| {
            let origin_y = render_origin_y(root, area);
            if self
                .typography
                .document_typography
                .has_fractional_baseline()
            {
                let mut logical_y = origin_y as f32;
                self.render_node_with_logical_cursor(
                    canvas,
                    root,
                    area.x,
                    &mut logical_y,
                    area,
                    self.palette,
                );
            } else {
                let mut y = origin_y;
                self.render_node(canvas, root, area.x, &mut y, area, self.palette);
            }
        });
    }

    pub(super) fn measured_scroll_node_height(
        &self,
        node: &UiNode,
        text_context: UiTreeTextContext<'_>,
        x: usize,
        area: UiTreeRenderArea,
    ) -> usize {
        self.scroll_height_cache
            .borrow_mut()
            .height(node, text_context, x, area)
    }

    pub(super) fn text_context(&self, palette: UiTreeCanvasPalette) -> UiTreeTextContext<'_> {
        UiTreeTextContext {
            text: &self.document_text,
            export_text: &self.export_text,
            code_text: &self.code_text,
            palette,
            typography: self.typography,
        }
    }
}

#[cfg(test)]
#[path = "ui_tree_canvas/direct_render_tests.rs"]
mod direct_render_tests;
