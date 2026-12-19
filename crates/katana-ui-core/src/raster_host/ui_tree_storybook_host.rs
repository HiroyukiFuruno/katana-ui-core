use super::canvas::Canvas;
use super::document_typography::UiTreeDocumentTypography;
use super::ui_tree_canvas::UiTreeCanvasRenderer;
use super::ui_tree_canvas_context_menu::UiTreeContextMenuRenderer;
use super::ui_tree_canvas_types::{
    UiTreeHostActionHit, UiTreeHostActionHitQuery, UiTreeInteractionTarget, UiTreeNodeHit,
    UiTreeRenderArea,
};
use katana_ui_core::render_model::{UiCursor, UiGridCellAppearance, UiNode, UiNodeId};
use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};
use katana_ui_core::theme::ThemeSnapshot;

pub struct UiTreeStorybookHost {
    renderer: UiTreeCanvasRenderer,
}

impl UiTreeStorybookHost {
    #[must_use]
    pub fn new(theme: ThemeSnapshot) -> Self {
        Self::with_document_typography(theme, UiTreeDocumentTypography::default())
    }

    /// Creates a host with optional document-role typography overrides.
    #[must_use]
    pub fn with_document_typography(
        theme: ThemeSnapshot,
        document_typography: UiTreeDocumentTypography,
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
            UiTreeDocumentTypography::default(),
        )
    }

    /// Creates a host with explicit text-raster and document-role typography settings.
    #[must_use]
    pub fn with_text_raster_config_and_document_typography(
        theme: ThemeSnapshot,
        text_raster_config: PlatformTextRasterConfig,
        face_selection: PlatformTextFaceSelection,
        document_typography: UiTreeDocumentTypography,
    ) -> Self {
        Self {
            renderer: UiTreeCanvasRenderer::with_text_raster_config_and_document_typography(
                theme,
                text_raster_config,
                face_selection,
                document_typography,
            ),
        }
    }

    /// Measures cell text using the same settings as rendering, before clipping.
    #[must_use]
    pub fn grid_cell_line_count(
        &self,
        text: &str,
        appearance: &UiGridCellAppearance,
        outer_width: usize,
    ) -> usize {
        self.renderer
            .grid_cell_line_count(text, appearance, outer_width)
    }

    pub fn render(&self, canvas: &mut Canvas, root: &UiNode, area: UiTreeRenderArea) {
        self.renderer.render(canvas, root, area);
    }

    #[must_use]
    pub fn context_menu_item_id_at(root: &UiNode, x: f32, y: f32) -> Option<String> {
        UiTreeContextMenuRenderer::item_id_at(root, x, y)
    }

    #[must_use]
    pub fn context_menu_host_action_at(
        root: &UiNode,
        x: f32,
        y: f32,
    ) -> Option<katana_ui_core::render_model::UiHostActionPlan> {
        UiTreeContextMenuRenderer::host_action_at(root, x, y)
    }

    #[must_use]
    pub fn context_menu_item_center_for_id(root: &UiNode, item_id: &str) -> Option<(f32, f32)> {
        UiTreeContextMenuRenderer::item_center_for_id(root, item_id)
    }
}

#[path = "ui_tree_storybook_host/hit_collection.rs"]
mod hit_collection;
#[path = "ui_tree_storybook_host/pointer_queries.rs"]
mod pointer_queries;
