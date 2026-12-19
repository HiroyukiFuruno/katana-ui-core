#[cfg(test)]
use super::RichTextStyle;

use super::text_runtime::{RichTextDrawRequest, default_line_height};

use super::{Canvas, RichTextBidiContext, RichTextLineSpan, TextRenderer};

#[cfg(test)]
#[path = "text_rich/text_rich_tests.rs"]
mod tests;

#[path = "text_rich/rich_draw_line.rs"]
mod rich_draw_line;

#[path = "text_rich/span_layout_rich.rs"]
mod span_layout_rich;
#[cfg(test)]
use span_layout_rich::source_span_layout;
