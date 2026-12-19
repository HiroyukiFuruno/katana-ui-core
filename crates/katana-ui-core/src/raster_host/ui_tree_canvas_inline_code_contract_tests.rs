use crate::raster_host::text::{RichTextLineSpan, RichTextStyle, TextRenderer};

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeTextMetrics;

use crate::raster_host::ui_tree_canvas_types::UiTreeHostActionHit;

use crate::raster_host::{
    Canvas, UiTreeCanvasRenderer, UiTreeDocumentTypography, UiTreeHitRect, UiTreeRenderArea,
    UiTreeTextRoleBaselineTypography,
};

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle};

use katana_ui_core::text_raster::{PlatformTextFaceSelection, PlatformTextRasterConfig};

use katana_ui_core::theme::ThemeSnapshot;

#[path = "ui_tree_canvas_inline_code_contract_test_support.rs"]
mod contract_support;

const AREA_WIDTH: usize = 480;

/* WHY: 二段落目の glyph/hit/selection 契約を viewport clipping ではなく描画結果で検証する。 */
const AREA_HEIGHT: usize = 128;

const HEADING_3_FONT_SIZE: f32 = 20.0;

const HEADING_3_LINE_BOX_HEIGHT: f32 = 28.0;

const HEADING_3_BASELINE: f32 = 20.5;

const LINK_TARGET: &str = "https://example.test/inline-code";

const CODE_TEXT: &str = "<h1 align=\"center\">";

const CODE_LINK_TEXT: &str = " <h1 align=\"center\"> ";

#[path = "ui_tree_canvas_inline_code_contract_tests/code_glyph_mask.rs"]
mod code_glyph_mask;
use code_glyph_mask::{assert_bidi_inline_code_canvas, glyph_mask_summary, link_color_mask};

#[path = "ui_tree_canvas_inline_code_contract_tests/code_inline_link.rs"]
mod code_inline_link;
