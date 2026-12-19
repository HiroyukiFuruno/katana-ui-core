use super::text_runtime::{RichTextDrawRequest, ui_span};

use super::{Canvas, RichTextBidiContext, RichTextLineSpan, RichTextStyle, TextRenderer};

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::theme::FontToken;

struct RichTextLineBox {
    top: f32,
    height: f32,
    baseline_from_top: f32,
}

#[path = "text_line_box/box_draw_line.rs"]
mod box_draw_line;

#[path = "text_line_box/line_rich_draw.rs"]
mod line_rich_draw;
pub(super) use line_rich_draw::draw_origin_for_target_baseline;
