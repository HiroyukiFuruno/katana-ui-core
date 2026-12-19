use crate::raster_host::canvas::Canvas;

use katana_ui_core::facade::UiCoreFacade;

#[cfg(feature = "raster-host")]
use katana_ui_core::text_raster::PlatformFontCatalogFingerprint;

use katana_ui_core::text_raster::{
    PlatformTextFaceSelection, PlatformTextRasterConfig, PlatformTextRasterizer,
};

#[path = "text_types.rs"]
mod text_types;

pub use text_types::TextRenderer;

pub(crate) use text_types::{RichTextBidiContext, RichTextLineSpan, RichTextStyle};

#[path = "text_line_box.rs"]
mod text_line_box;

#[path = "text_rich.rs"]
mod text_rich;

#[path = "text_runtime.rs"]
mod text_runtime;

#[path = "text_runtime_paint.rs"]
mod text_runtime_paint;

#[path = "text_style.rs"]
mod text_style;

use text_runtime::{default_line_height, resolve_font, ui_span};

#[cfg(test)]
#[path = "text/tests.rs"]
mod tests;

#[path = "text/measure_width_emoji.rs"]
mod measure_width_emoji;

#[path = "text/draw_config_raster.rs"]
mod draw_config_raster;
