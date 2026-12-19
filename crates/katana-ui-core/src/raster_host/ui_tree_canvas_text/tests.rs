use super::{
    UiTreeRenderArea, UiTreeTextContext, UiTreeTextMetrics, UiTreeTextRenderer,
    explicit_or_content_height, renderer_for_role, text_clip_height,
};

use crate::raster_host::canvas::Canvas;

use crate::raster_host::text::TextRenderer;

use crate::raster_host::ui_tree_canvas_palette::UiTreeCanvasPalette;

use crate::raster_host::ui_tree_canvas_text_metrics::UiTreeDocumentTypography;

use crate::test_assert::KucTestExpect;

use katana_ui_core::atom::Text;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::{
    UiCommonProps, UiDimension, UiEdgeInsets, UiInteractionState, UiNode, UiNodeKind, UiTextProps,
    UiTextSpan, UiTextSpanStyle,
};

use katana_ui_core::theme::ThemeSnapshot;

fn horizontal_non_background_bounds(canvas: &Canvas, background: u32) -> Option<(usize, usize)> {
    let mut min_x = usize::MAX;
    let mut max_x = 0usize;
    for (index, pixel) in canvas.pixels().iter().enumerate() {
        if *pixel == background {
            continue;
        }
        let x = index % canvas.width();
        min_x = min_x.min(x);
        max_x = max_x.max(x);
    }
    (min_x <= max_x).then_some((min_x, max_x))
}

#[path = "tests/fractional_text_origin.rs"]
mod fractional_text_origin;
use fractional_text_origin::render_area;

#[path = "tests/height_explicit_text.rs"]
mod height_explicit_text;
use height_explicit_text::text_context;
