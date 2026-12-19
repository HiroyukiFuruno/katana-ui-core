use super::super::super::canvas::Canvas;
use super::super::super::ui_tree_canvas_palette::UiTreeCanvasPalette;
use super::super::super::ui_tree_canvas_text_metrics::UiTreeTextMetrics;
use katana_ui_core::render_model::{UiTextSpan, UiTextSpanStyle};

const CURRENT_HIGHLIGHT_BACKGROUND: u32 = 0x654100;
const INLINE_CODE_LEFT_PADDING: usize = 4;
const INLINE_CODE_EXTRA_WIDTH: usize = 8;
const INLINE_CODE_Y_OFFSET_SCALE: f32 = 0.08;
const INLINE_CODE_HEIGHT_SCALE: f32 = 1.24;
const ALPHA_CHANNEL_INDEX: usize = 3;
const RED_CHANNEL_INDEX: usize = 0;
const GREEN_CHANNEL_INDEX: usize = 1;
const BLUE_CHANNEL_INDEX: usize = 2;
const RGBA_CHANNEL_COUNT: usize = 4;
const TRANSPARENT_ALPHA: u8 = 0;
const RED_SHIFT: u32 = 16;
const GREEN_SHIFT: u32 = 8;

#[cfg(test)]
#[path = "ui_tree_canvas_text_highlight_theme_tests.rs"]
mod highlight_theme_tests;

pub(super) fn draw_span_background(
    canvas: &mut Canvas,
    x: usize,
    y: f32,
    width: usize,
    style: UiTextSpanStyle,
    palette: UiTreeCanvasPalette,
    metrics: UiTreeTextMetrics,
    raster_baseline: f32,
) {
    if style.current_highlight {
        canvas.fill_rect_at_logical_y(
            x,
            y,
            width,
            metrics.highlight_box_height(),
            CURRENT_HIGHLIGHT_BACKGROUND,
        );
        return;
    }
    if style.highlight {
        canvas.blend_rect_at_logical_y(
            x,
            y,
            width,
            metrics.highlight_box_height(),
            palette.text_highlight_background,
            palette.text_highlight_alpha,
        );
        return;
    }
    if style.inline_code {
        canvas.fill_rect_at_logical_y(
            x.saturating_sub(INLINE_CODE_LEFT_PADDING),
            y + inline_code_y_offset(metrics) as f32
                + inline_code_raster_baseline_delta(metrics, raster_baseline),
            width.saturating_add(INLINE_CODE_EXTRA_WIDTH),
            inline_code_height(metrics) as f32,
            palette.inline_code_background,
        );
    }
}

fn inline_code_raster_baseline_delta(metrics: UiTreeTextMetrics, raster_baseline: f32) -> f32 {
    let Some(target_baseline) = metrics.baseline_from_line_box_top else {
        return 0.0;
    };
    target_baseline - raster_baseline
}

fn inline_code_y_offset(metrics: UiTreeTextMetrics) -> usize {
    (metrics.font_size * INLINE_CODE_Y_OFFSET_SCALE)
        .floor()
        .max(0.0) as usize
}

fn inline_code_height(metrics: UiTreeTextMetrics) -> usize {
    (metrics.font_size * INLINE_CODE_HEIGHT_SCALE)
        .floor()
        .max(1.0) as usize
}

pub(super) fn span_color(span: &UiTextSpan, palette: UiTreeCanvasPalette) -> u32 {
    if span.style.color_rgba[ALPHA_CHANNEL_INDEX] > TRANSPARENT_ALPHA {
        return rgba_to_rgb(span.style.color_rgba);
    }
    if !span.link_target.is_empty() {
        return palette.link;
    }
    palette.text
}

pub(super) fn should_underline(span: &UiTextSpan) -> bool {
    !span.link_target.is_empty() || span.style.underline
}

pub(super) fn should_strikethrough(span: &UiTextSpan) -> bool {
    span.style.strikethrough
}

fn rgba_to_rgb(value: [u8; RGBA_CHANNEL_COUNT]) -> u32 {
    (u32::from(value[RED_CHANNEL_INDEX]) << RED_SHIFT)
        | (u32::from(value[GREEN_CHANNEL_INDEX]) << GREEN_SHIFT)
        | u32::from(value[BLUE_CHANNEL_INDEX])
}

#[cfg(test)]
#[path = "ui_tree_canvas_text_span_style/tests.rs"]
mod tests;
