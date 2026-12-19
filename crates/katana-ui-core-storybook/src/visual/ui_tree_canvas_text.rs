use super::canvas::Canvas;

use super::text::TextRenderer;

use super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use super::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::render_model::{UiDimension, UiNode};

#[path = "ui_tree_canvas_text_draw.rs"]
mod text_draw;

#[path = "ui_tree_canvas_text_lines.rs"]
mod text_lines;

#[path = "ui_tree_canvas_text_table.rs"]
mod text_table;

#[path = "ui_tree_canvas_text_types.rs"]
mod text_types;

use text_draw::{UiTreeTextDrawGeometry, draw_text_node};

use text_lines::UiTreeTextLines;

use text_table::{UiTreeTextTable, UiTreeTextTableContext};

pub(super) use text_types::{UiTreeTextContext, UiTreeTextRenderer};

fn draw_table_node(
    canvas: &mut Canvas,
    context: UiTreeTextContext<'_>,
    node: &UiNode,
    content_x: usize,
    y: &mut usize,
    area: UiTreeRenderArea,
    renderer: &TextRenderer,
    metrics: UiTreeTextMetrics,
    requested_height: usize,
) {
    let content_height = UiTreeTextTable::content_height(renderer, node, content_x, area, metrics);
    let advance_height = explicit_or_content_height(requested_height, content_height);
    canvas.with_clip(
        content_x,
        *y,
        text_clip_width(node, area, content_x),
        advance_height,
        &mut |canvas| {
            UiTreeTextTable::draw(
                canvas,
                UiTreeTextTableContext {
                    renderer,
                    node,
                    area,
                    palette: context.palette,
                    metrics,
                },
                content_x,
                *y,
            );
        },
    );
    *y = y.saturating_add(advance_height);
}

#[cfg(test)]
#[path = "ui_tree_canvas_text/tests.rs"]
mod tests;

#[path = "ui_tree_canvas_text/text_renderer_width.rs"]
mod text_renderer_width;
use text_renderer_width::{explicit_or_content_height, text_advance_height, text_clip_width};

#[cfg(test)]
use text_renderer_width::renderer_for_role;
