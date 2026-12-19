use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::ui_tree_canvas_text_role::UiTreeTextRoleRenderer;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiDimension, UiNode};

#[path = "ui_tree_canvas_text_cursor.rs"]
mod text_cursor;

#[path = "ui_tree_canvas_text_draw.rs"]
mod text_draw;

#[path = "ui_tree_canvas_text_lines.rs"]
pub(in crate::raster_host) mod text_lines;

#[path = "ui_tree_canvas_text_table.rs"]
mod text_table;

#[path = "ui_tree_canvas_text_types.rs"]
mod text_types;

use text_cursor::logical_canvas_boundary;

use text_draw::{
    UiTreeTextDrawContext, UiTreeTextDrawLayout, draw_table_at_logical_y,
    draw_text_content_at_logical_y,
};

use text_lines::UiTreeTextLines;

use text_table::UiTreeTextTable;

pub(super) use text_types::{UiTreeTextContext, UiTreeTextRenderer};

const TEXT_CLIP_VERTICAL_GUARD_RATIO: f32 = 0.35;

struct NonTableDrawRequest<'a> {
    context: UiTreeTextDrawContext<'a>,
    x: usize,
    content_x: usize,
    logical_y: f32,
    requested_height: usize,
}

fn remaining_width(area: UiTreeRenderArea, x: usize) -> usize {
    area.width.saturating_sub(x.saturating_sub(area.x)).max(1)
}

fn dimension_px(value: &UiDimension) -> usize {
    match value {
        UiDimension::Px(value) => usize::from(*value),
        _ => 0,
    }
}

fn padding_right(node: &UiNode) -> usize {
    dimension_px(&node.props().common.padding.right)
}

fn margin_left(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.left)
}

fn margin_right(node: &UiNode) -> usize {
    dimension_px(&node.props().common.margin.right)
}

fn text_content_x(node: &UiNode, x: usize) -> usize {
    x.saturating_add(margin_left(node))
}

fn text_clip_width(node: &UiNode, area: UiTreeRenderArea, content_x: usize) -> usize {
    remaining_width(area, content_x)
        .saturating_sub(padding_right(node))
        .saturating_sub(margin_right(node))
        .max(1)
}

fn text_advance_height(
    requested_height: usize,
    line_count: usize,
    metrics: UiTreeTextMetrics,
) -> usize {
    if requested_height > 0 {
        return requested_height;
    }
    text_line_box_height(line_count, metrics)
}

fn text_line_box_height(line_count: usize, metrics: UiTreeTextMetrics) -> usize {
    (line_count as f32 * metrics.line_box_height)
        .ceil()
        .max(1.0) as usize
}

fn explicit_or_content_height(requested_height: usize, content_height: usize) -> usize {
    if requested_height > 0 {
        return requested_height.max(content_height);
    }
    content_height
}

fn text_clip_height(
    requested_height: usize,
    line_count: usize,
    metrics: UiTreeTextMetrics,
) -> usize {
    let line_height = metrics.top_margin.saturating_add(
        text_line_box_height(line_count, metrics).saturating_add(text_clip_guard(metrics)),
    );
    if requested_height > 0 {
        return requested_height.max(line_height);
    }
    metrics.background_height.max(line_height)
}

fn text_clip_guard(metrics: UiTreeTextMetrics) -> usize {
    (metrics.font_size * TEXT_CLIP_VERTICAL_GUARD_RATIO)
        .ceil()
        .max(0.0) as usize
}

fn renderer_for_role<'a>(
    text: &'a TextRenderer,
    export_text: &'a TextRenderer,
    code_text: &'a TextRenderer,
    role: &str,
) -> &'a TextRenderer {
    if role == "code" || role == "document-code" {
        return code_text;
    }
    if role == "document-export-body" {
        return export_text;
    }
    text
}

#[cfg(test)]
#[path = "ui_tree_canvas_text/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text/draw.rs"]
mod draw;
pub(in crate::raster_host) use draw::is_paragraph_separator;
