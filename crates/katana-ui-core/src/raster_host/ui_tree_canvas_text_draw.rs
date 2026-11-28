use super::super::canvas::Canvas;
use super::super::text::TextRenderer;
use super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use super::super::ui_tree_canvas_types::UiTreeRenderArea;
use super::UiTreeTextContext;
use super::text_cursor::logical_canvas_boundary;
use super::text_lines::{UiTreeTextLineContext, UiTreeTextLines};
use super::text_table::{UiTreeTextTable, UiTreeTextTableContext};
use katana_ui_core::render_model::UiNode;

#[derive(Clone, Copy)]
pub(super) struct UiTreeTextDrawContext<'a> {
    pub(super) text: UiTreeTextContext<'a>,
    pub(super) node: &'a UiNode,
    pub(super) area: UiTreeRenderArea,
    pub(super) renderer: &'a TextRenderer,
    pub(super) metrics: UiTreeTextMetrics,
}

#[derive(Clone, Copy)]
pub(super) struct UiTreeTextDrawLayout {
    pub(super) content_x: usize,
    pub(super) logical_y: f32,
    pub(super) clip_height: usize,
    pub(super) clip_width: usize,
}

pub(super) fn draw_table_at_logical_y(
    canvas: &mut Canvas,
    context: UiTreeTextDrawContext<'_>,
    layout: UiTreeTextDrawLayout,
) {
    let physical_y = logical_canvas_boundary(layout.logical_y);
    canvas.with_fractional_y_origin(layout.logical_y, physical_y, |canvas| {
        canvas.with_clip(
            layout.content_x,
            physical_y,
            layout.clip_width,
            layout.clip_height,
            &mut |canvas| {
                UiTreeTextTable::draw(
                    canvas,
                    UiTreeTextTableContext {
                        renderer: context.renderer,
                        node: context.node,
                        area: context.area,
                        palette: context.text.palette,
                        metrics: context.metrics,
                    },
                    layout.content_x,
                    physical_y,
                );
            },
        );
    });
}

pub(super) fn draw_text_content_at_logical_y(
    canvas: &mut Canvas,
    context: UiTreeTextDrawContext<'_>,
    layout: UiTreeTextDrawLayout,
) {
    let line_context = UiTreeTextLineContext {
        renderer: context.renderer,
        code_renderer: context.text.code_text,
        node: context.node,
        area: context.area,
        palette: context.text.palette,
        metrics: context.metrics,
    };
    let text_y = layout.logical_y + context.metrics.top_margin as f32;
    canvas.with_clip_at_logical_y(
        layout.content_x,
        layout.logical_y,
        layout.clip_width,
        layout.clip_height as f32,
        &mut |canvas| {
            if context.node.props().text.spans.is_empty() {
                UiTreeTextLines::draw_plain_at_logical_y(
                    canvas,
                    line_context,
                    layout.content_x,
                    layout.content_x,
                    text_y,
                );
            } else {
                UiTreeTextLines::draw_spans_at_logical_y(
                    canvas,
                    line_context,
                    layout.content_x,
                    text_y,
                );
            }
        },
    );
}
