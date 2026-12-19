use super::text_runtime_paint::{
    draw_raster, record_runtime_text_run, record_runtime_text_run_with_raster_prefix,
    visible_raster_width,
};

#[cfg(test)]
use super::text_runtime_paint::{selection_glyph_positions, selection_glyph_widths};

use super::{RichTextBidiContext, RichTextLineSpan, RichTextStyle, TextRenderer};

use crate::raster_host::canvas::Canvas;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{UiTextSpan, UiTextSpanStyle};

use katana_ui_core::text_raster::{PlatformTextRaster, PlatformTextRasterRequest};

use katana_ui_core::theme::{FontFamily, FontToken};

const LINE_HEIGHT_RATIO: f32 = 1.45;

const REGULAR_WEIGHT: u16 = 400;

const FALLBACK_FONT_SIZE: f32 = 14.0;

const FALLBACK_FONT_NAME: &str = "body";

const CODE_FONT_ROLE: &str = "code";

const SHORTCUT_FONT_ROLE: &str = "shortcut";

const RGBA_COMPONENT_COUNT: usize = 4;

const RGBA_RED_BIT_SHIFT: u32 = 16;

const RGBA_GREEN_BIT_SHIFT: u32 = 8;

const RGBA_CHANNEL_MASK: u32 = 0xff;

const OPAQUE_ALPHA: u8 = u8::MAX;

const TRANSPARENT_RGBA: [u8; RGBA_COMPONENT_COUNT] = [0; RGBA_COMPONENT_COUNT];

pub(super) struct RichTextDrawRequest {
    pub(super) x: isize,
    pub(super) paint_origin_y: f32,
    pub(super) text_run_origin_y: f32,
    pub(super) scale_factor: f32,
    pub(super) raster_vertical_scale: f32,
    pub(super) font: FontToken,
    pub(super) line_height_px: f32,
    pub(super) resolved_rtl: Option<bool>,
}

#[cfg(test)]
#[path = "text_runtime/tests.rs"]
mod tests;

#[path = "text_runtime/span.rs"]
mod span;
pub(super) use span::{resolve_font, ui_span};

#[path = "text_runtime/request_draw_rich.rs"]
mod request_draw_rich;
pub(super) use request_draw_rich::default_line_height;
