use katana_ui_core::render_model::UiNode;

const UI_FONT_SIZE: f32 = 14.0;

const UI_LINE_HEIGHT: usize = 20;

const UI_TOP_MARGIN: usize = 0;

const UI_HIGHLIGHT_HEIGHT: usize = 12;

const HEADING_FONT_SIZE: f32 = 36.0;

const HEADING_LINE_HEIGHT: usize = 68;

const HEADING_TOP_MARGIN: usize = 16;

const EXPORT_HEADING_FONT_SIZE: f32 = 40.0;

const EXPORT_HEADING_2_FONT_SIZE: f32 = 34.0;

const EXPORT_HEADING_3_FONT_SIZE: f32 = 28.0;

const EXPORT_HEADING_LINE_HEIGHT: usize = 92;

const EXPORT_HEADING_2_LINE_HEIGHT: usize = 78;

const EXPORT_HEADING_3_LINE_HEIGHT: usize = 66;

const EXPORT_HEADING_2_TOP_MARGIN: usize = 14;

const EXPORT_HEADING_3_TOP_MARGIN: usize = 12;

const HEADING_2_FONT_SIZE: f32 = 34.0;

const HEADING_2_LINE_HEIGHT: usize = 58;

const HEADING_2_TOP_MARGIN: usize = 14;

const HEADING_3_FONT_SIZE: f32 = 32.0;

const HEADING_3_LINE_HEIGHT: usize = 52;

const HEADING_3_TOP_MARGIN: usize = 12;

const BODY_FONT_SIZE: f32 = 24.0;

const BODY_LINE_HEIGHT: usize = 34;

const BODY_TOP_MARGIN: usize = 0;

const COMPACT_BODY_FONT_SIZE: f32 = 14.0;

const COMPACT_BODY_LINE_HEIGHT: usize = 23;

const COMPACT_HTML_BODY_LINE_HEIGHT: usize = 21;

const COMPACT_ALERT_LINE_HEIGHT: usize = 28;

const HTML_EXPORT_SURFACE_TOP_MARGIN: usize = 5;

const ALERT_TOP_MARGIN: usize = 16;

const CODE_FONT_SIZE: f32 = 22.0;

const CODE_LINE_HEIGHT: usize = 34;

const CODE_TOP_MARGIN: usize = 0;

const TABLE_FONT_SIZE: f32 = 22.0;

const TABLE_LINE_HEIGHT: usize = 34;

const DOCUMENT_BODY_FONT_ROLE: &str = "document-body";

const DOCUMENT_CODE_FONT_ROLE: &str = "document-code";

const KATANA_LONG_HEADING_2_TOP_MARGIN_PX: usize = 15;

#[path = "ui_tree_canvas_text_metrics_document_overrides.rs"]
mod document_overrides;

#[path = "ui_tree_canvas_text_document_typography.rs"]
mod document_typography;

#[path = "ui_tree_canvas_text_metric_roles.rs"]
mod metric_roles;

#[path = "ui_tree_canvas_text_metric_scaling.rs"]
mod metric_scaling;

use document_overrides::{has_active_document_role_typography, with_document_typography};

pub(in crate::raster_host) use document_typography::UiTreeDocumentTypography;

use metric_roles::{
    compact_heading_font_size, compact_heading_line_height, html_body_font_size,
    is_document_body_role, is_export_heading_1_role, is_export_heading_2_role,
    is_export_heading_3_role, is_heading_1_role, is_heading_2_role, is_heading_3_role,
    is_heading_role, is_html_role, is_long_heading_2_role, is_preview_html_body_role,
};

use metric_scaling::{
    dimension_px, scale_usize, scaled_document_text_line_height, strikethrough_offset,
    underline_offset,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct UiTreeTextMetrics {
    pub(super) font_size: f32,
    pub(super) line_height: usize,
    pub(super) line_box_height: f32,
    pub(super) top_margin: usize,
    pub(super) baseline_from_line_box_top: Option<f32>,
    pub(super) background_height: usize,
    pub(super) highlight_height: usize,
    pub(super) underline_offset: usize,
    pub(super) strikethrough_offset: usize,
    pub(super) raster_vertical_scale: f32,
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_metrics/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text_metrics/for_role.rs"]
mod for_role;

#[path = "ui_tree_canvas_text_metrics/document_typography_node.rs"]
mod document_typography_node;
