use crate::visual::canvas::Canvas;
use katana_ui_core::facade::UiCoreFacade;
use katana_ui_core::render_model::{UiTextSpan, UiTextSpanStyle};
use katana_ui_core::text_raster::{
    PlatformTextRaster, PlatformTextRasterConfig, PlatformTextRasterRequest, PlatformTextRasterizer,
};
use katana_ui_core::theme::{FontFamily, FontToken};
use unicode_segmentation::UnicodeSegmentation;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextCacheStats {
    pub(crate) entries: usize,
    pub(crate) raster_misses: usize,
    pub(crate) font_database_loads: usize,
}
#[path = "text_types.rs"]
mod text_types;
pub use text_types::TextRenderer;
pub(crate) use text_types::{
    RichTextLineSpan, RichTextStyle, TextBox, TextHorizontalAlign, TextOrigin, TextVerticalAlign,
    TextVerticalBox,
};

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
const RGBA_ALPHA_COMPONENT_INDEX: usize = 3;
const OPAQUE_ALPHA: u8 = u8::MAX;
const TRANSPARENT_RGBA: [u8; RGBA_COMPONENT_COUNT] = [0; RGBA_COMPONENT_COUNT];
const VERTICAL_SCALE_COVERAGE_ROWS_PER_UNIT: f32 = 6.0;

include!("text_renderer_methods_1.rs");
include!("text_renderer_methods_2.rs");
include!("text_helpers.rs");
include!("text_value_types.rs");
