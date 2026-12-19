use super::{
    MAX_PLAIN_LINE_CACHE_ENTRIES, PLAIN_LINE_CACHE, PlainLineCacheKey, UiTreeTextWrap,
    WrappedTextLine, alert_plain_lines, available_width, fixed_char_chunks, remember_plain_lines,
    span_no_wrap_lines, span_segments, span_width,
};

use crate::raster_host::text::TextRenderer;

use crate::raster_host::ui_tree_canvas_text_line_width::{SpanTextRenderers, whitespace_width};

use crate::raster_host::ui_tree_canvas_text_metrics::{
    UiTreeDocumentTypography, UiTreeTextMetrics,
};

use crate::raster_host::ui_tree_canvas_types::UiTreeRenderArea;

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiNode, UiNodeKind, UiTextProps, UiTextSpan,
    UiTextSpanStyle, UiTextWrapMode,
};

use katana_ui_core::text_raster::{PlatformFontCatalogFingerprint, PlatformTextFaceSelection};

use katana_ui_core::theme::{FontFamily, FontToken, ThemeSnapshot};

#[path = "tests/width_at_centered.rs"]
mod width_at_centered;

#[path = "tests/code_inline_compact.rs"]
mod code_inline_compact;
use code_inline_compact::assert_compact_inline_code_wraps_like_viewer_surface;

#[path = "tests/text_wrap_plain.rs"]
mod text_wrap_plain;

#[path = "tests/preview_paragraphs.rs"]
mod preview_paragraphs;

#[path = "tests/same_uses_width.rs"]
mod same_uses_width;

#[path = "tests/explicit_line_metadata.rs"]
mod explicit_line_metadata;
