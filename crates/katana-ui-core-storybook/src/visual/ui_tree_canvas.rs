use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_choice_control::UiTreeChoiceControlRenderer;

use super::ui_tree_canvas_context_menu::UiTreeContextMenuRenderer;

use super::ui_tree_canvas_control::UiTreeControlRenderer;

use super::ui_tree_canvas_hit_metrics::{
    INDENT, NODE_GAP, TEXT_HEIGHT, absolute_child_rect, has_absolute_child, is_absolute,
    render_origin_y,
};

use super::ui_tree_canvas_layout::UiTreeLayoutRenderer;

use super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::ui_tree_canvas_scroll;

use super::ui_tree_canvas_scroll_height_cache::MeasuredNodeHeightCache;

use super::ui_tree_canvas_settings::{UiTreeSettingsContext, UiTreeSettingsRenderer};

use super::ui_tree_canvas_text::{UiTreeTextContext, UiTreeTextRenderer};

use super::ui_tree_canvas_text_metrics::{UiTreeDocumentTypography, UiTreeTextMetrics};

use super::ui_tree_canvas_tree::UiTreeViewRenderer;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiVisualRole};

use katana_ui_core::theme::ThemeSnapshot;

#[path = "ui_tree_canvas_geometry.rs"]
mod geometry;

#[path = "ui_tree_canvas_renderer_methods.rs"]
mod renderer_methods;

#[path = "ui_tree_canvas_renderer_types.rs"]
mod renderer_types;

pub(in crate::visual) use geometry::is_outside_vertical_viewport;

use geometry::{
    ContainerPadding, child_container_x, child_render_area, dimension_px, draw_hover_background,
    draw_hover_surface, draw_label, gap_after_child, remaining_width, should_draw_container_label,
    stack_frame_height,
};

pub use renderer_types::UiTreeCanvasRenderer;

const TEXT_SIZE: f32 = 14.0;

const DOCUMENT_BODY_FONT_ROLE: &str = "document-body";

const DOCUMENT_EXPORT_BODY_FONT_ROLE: &str = "document-export-body";

#[cfg(test)]
#[path = "ui_tree_canvas/direct_render_tests.rs"]
mod direct_render_tests;

#[path = "ui_tree_canvas/height_node_text.rs"]
mod height_node_text;
use height_node_text::visible_node_height;

#[path = "ui_tree_canvas/node_render_draw.rs"]
mod node_render_draw;
