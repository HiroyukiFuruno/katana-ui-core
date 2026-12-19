use super::super::canvas::Canvas;

use super::super::canvas_text_selection_visual_line::resolve_text_selection_line_id;

use super::super::text::{RichTextLineSpan, TextRenderer};

use super::super::ui_tree_canvas_palette::UiTreeCanvasPalette;

use super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;

use super::super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};

use std::borrow::Cow;

#[path = "ui_tree_canvas_text_lines_bidi_context.rs"]
mod bidi_context;

#[path = "ui_tree_canvas_text_lines_draw.rs"]
mod draw;

#[path = "ui_tree_canvas_text_lines_decoration.rs"]
mod line_decoration;

#[path = "ui_tree_canvas_text_lines_plain.rs"]
mod plain;

#[path = "ui_tree_canvas_text_lines_raster_run_draw.rs"]
mod raster_run_draw;

#[path = "ui_tree_canvas_text_lines_raster_runs.rs"]
mod raster_runs;

#[path = "ui_tree_canvas_text_lines_rich_span.rs"]
mod rich_span;

#[path = "ui_tree_canvas_text_lines_span_geometry.rs"]
mod span_geometry;

#[path = "ui_tree_canvas_text_span_style.rs"]
mod span_style;

#[path = "ui_tree_canvas_text_wrap.rs"]
pub(in crate::raster_host) mod text_wrap;

#[path = "ui_tree_canvas_text_wrap_state.rs"]
mod wrap_state;

use crate::raster_host::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_line_width, span_part_width,
    span_visible_part_bounds, span_visible_part_bounds_with_edges,
};

use draw::{SpanLineDrawInput, collect_span_geometry, draw_span_line_artifacts};

pub(super) use line_decoration::underline_y_offset;

use line_decoration::{TextDecorationLine, decoration_y};

use plain::draw_plain_at_logical_y as draw_plain_lines_at_logical_y;

use raster_run_draw::RasterRun;

pub(in crate::raster_host) use raster_runs::{PositionedSpan, visual_span_positions};

use rich_span::rich_line_span;

use span_geometry::push_span_geometry;

use span_style::{draw_span_background, span_color};

use text_wrap::UiTreeTextWrap;

use wrap_state::WrappedTextLine;

const UNDERLINE_HEIGHT_BOTTOM_PADDING: usize = 3;

pub(super) struct UiTreeTextLines;

#[derive(Clone, Copy)]
pub(super) struct UiTreeTextLineContext<'a> {
    pub(super) renderer: &'a TextRenderer,
    pub(super) code_renderer: &'a TextRenderer,
    pub(super) node: &'a UiNode,
    pub(super) area: UiTreeRenderArea,
    pub(super) palette: UiTreeCanvasPalette,
    pub(super) metrics: UiTreeTextMetrics,
}

type SpanBackground = (usize, usize, UiTextSpanStyle);

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ui_tree_canvas_text_lines/legacy_fractional_origin_tests.rs"]
mod legacy_fractional_origin_tests;

#[path = "ui_tree_canvas_text_lines/line_x.rs"]
mod line_x;
pub(in crate::raster_host) use line_x::visible_line_y;
use line_x::{canvas_x, rendered_line_x, span_line_artifacts};

#[path = "ui_tree_canvas_text_lines/line_span.rs"]
mod line_span;
