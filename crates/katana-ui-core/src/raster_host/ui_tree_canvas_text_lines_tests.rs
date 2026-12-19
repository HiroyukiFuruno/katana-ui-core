use super::span_style::span_color;

use super::{UiTreeTextLineContext, UiTreeTextLines};

use crate::raster_host::canvas::Canvas;

use crate::raster_host::text::TextRenderer;

use crate::raster_host::ui_tree_canvas_text_line_width::{
    SpanTextRenderers, preserves_whitespace, span_part_width, span_visible_part_bounds,
    whitespace_width,
};

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{UiDimension, UiNode, UiTextSpan, UiTextSpanStyle};

use katana_ui_core::theme::{ColorToken, ThemeSnapshot};

const TEST_BACKGROUND: u32 = 0x151515;

const CURRENT_HIGHLIGHT_BACKGROUND: u32 = 0x654100;

const STRIKE_COLOR: u32 = 0xcc6633;

const RED_SHIFT: u32 = 16;

const GREEN_SHIFT: u32 = 8;

const CHANNEL_MASK: u32 = 0xff;

const TEST_CANVAS_WIDTH: usize = 320;

const TEST_CANVAS_HEIGHT: usize = 120;

const TEST_START_Y: usize = 8;

const TEST_SPAN_LOGICAL_Y: f32 = 48.0;

#[path = "ui_tree_canvas_text_lines_bidi_decoration_tests.rs"]
mod bidi_decoration_tests;

#[path = "ui_tree_canvas_text_lines_decoration_tests.rs"]
mod decoration_tests;

#[path = "ui_tree_canvas_text_lines_fractional_tests.rs"]
mod fractional_tests;

#[path = "ui_tree_canvas_text_lines_html_tests.rs"]
mod html_tests;

#[path = "ui_tree_canvas_text_lines_spacing_tests.rs"]
mod spacing_tests;

#[path = "ui_tree_canvas_text_lines_test_support.rs"]
mod support;

#[cfg(test)]
pub(super) use support::*;

#[path = "ui_tree_canvas_text_lines_tests/fractional_plain_spans.rs"]
mod fractional_plain_spans;

#[path = "ui_tree_canvas_text_lines_tests/span_clipped_painted.rs"]
mod span_clipped_painted;
