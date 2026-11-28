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

#[test]
fn inline_code_link_uses_the_code_measurement_for_its_glyph_and_hit() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let (expected_renderer, renderer) = inline_code_renderers(theme);
    let root = inline_code_link_node();
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    };
    let metrics = UiTreeTextMetrics::for_node_with_typography(&root, renderer.typography);
    let code_style = inline_code_style(metrics, palette);
    let code_width = renderer.code_text.measure_width_rich(CODE_TEXT, code_style);
    let hits = renderer.document_host_action_hit_rects(&root, area);
    let link_hit = hits
        .iter()
        .find(|hit| hit.action.payload == LINK_TARGET)
        .expect("inline-code link hit");
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, palette.background);
    let mut expected_code = Canvas::new(AREA_WIDTH, AREA_HEIGHT, palette.background);

    renderer.render(&mut canvas, &root, area);
    expected_renderer.draw_rich_line_signed_in_line_box(
        &mut expected_code,
        &expected_rich_line(&expected_renderer, metrics, palette),
        0,
        0.0,
        HEADING_3_LINE_BOX_HEIGHT,
        HEADING_3_BASELINE,
    );

    contract_support::assert_inline_code_masks(
        code_width,
        &expected_code,
        &canvas,
        palette,
        link_hit,
    );
    contract_support::assert_inline_code_copy(&canvas, CODE_LINK_TEXT);
}

fn inline_code_renderers(theme: ThemeSnapshot) -> (TextRenderer, UiTreeCanvasRenderer) {
    let facade = UiCoreFacade::new(theme.clone());
    let expected = TextRenderer::load(&facade, facade.default_font_role());
    let renderer = UiTreeCanvasRenderer::with_document_typography(
        theme,
        UiTreeDocumentTypography::new().with_heading_3_baseline(
            UiTreeTextRoleBaselineTypography::new(
                HEADING_3_FONT_SIZE,
                HEADING_3_LINE_BOX_HEIGHT,
                HEADING_3_BASELINE,
            ),
        ),
    );
    (expected, renderer)
}

#[test]
fn inline_code_after_each_bidi_paragraph_keeps_raster_run_and_link_hit() {
    let theme = ThemeSnapshot::dark();
    let renderer = UiTreeCanvasRenderer::new(theme.clone()).with_code_text_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: AREA_HEIGHT,
        scroll_y: 0.0,
    };

    for separator in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
        assert_bidi_inline_code_separator(&renderer, &theme, area, separator);
    }
}

fn assert_bidi_inline_code_separator(
    renderer: &UiTreeCanvasRenderer,
    theme: &ThemeSnapshot,
    area: UiTreeRenderArea,
    separator: &str,
) {
    let root = bidi_inline_code_root(separator);
    let hits = renderer.document_host_action_hit_rects(&root, area);
    let link_hit = hits
        .iter()
        .find(|hit| hit.action.payload == LINK_TARGET)
        .expect("the code link after the paragraph separator must retain its hit rect");
    assert!(link_hit.rect.width > 0 && link_hit.rect.height > 0);
    assert_bidi_inline_code_canvas(renderer, theme, area, separator, &root, link_hit);
}

fn bidi_inline_code_root(separator: &str) -> UiNode {
    let (leading, code) = if separator == "\r\n" {
        ("אבג\r".to_owned(), "\nxyz".to_owned())
    } else {
        (format!("אבג{separator}"), "xyz".to_owned())
    };
    Text::new(format!("אבג{separator}xyz"))
        .text_role("heading-3")
        .text_spans(vec![
            UiTextSpan::plain(leading),
            UiTextSpan {
                text: code,
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: LINK_TARGET.to_owned(),
            },
        ])
        .into()
}

fn assert_bidi_inline_code_canvas(
    renderer: &UiTreeCanvasRenderer,
    theme: &ThemeSnapshot,
    area: UiTreeRenderArea,
    separator: &str,
    root: &UiNode,
    link_hit: &UiTreeHostActionHit,
) {
    let palette = UiTreeCanvasPalette::from_theme(theme);
    let mut canvas = Canvas::new(AREA_WIDTH, AREA_HEIGHT, palette.background);
    renderer.render(&mut canvas, root, area);
    let run = canvas
        .text_runs()
        .iter()
        .find(|run| run.text().contains("xyz"))
        .expect("the code raster run after the paragraph separator must be emitted");
    let rect = (run.x(), run.y(), run.right(), run.bottom());
    let (left, right) = code_run_glyph_x_bounds(
        &canvas,
        rect,
        palette.background,
        palette.inline_code_background,
    )
    .expect("the code raster run after the paragraph separator must contain glyph pixels");
    assert_eq!(
        left, link_hit.rect.x,
        "the visible code glyph and link hit must start at the same x after {separator:?}"
    );
    assert_eq!(
        right - left,
        link_hit.rect.width,
        "the visible code glyph and link hit must have the same width after {separator:?}"
    );
    assert!(
        run.x() <= link_hit.rect.x
            && link_hit.rect.x.saturating_add(link_hit.rect.width) <= run.right(),
        "the code raster run must contain the link hit after {separator:?}"
    );
    assert_eq!(
        Some(format!("אבג{separator}xyz")),
        canvas.copy_text_in_selection(Some((0, 0)), Some((rect.2, rect.3))),
        "selection copy must retain the code fragment after {separator:?}"
    );
    assert!(
        canvas.draw_text_selection_highlight(
            Some((rect.0, rect.1)),
            Some((rect.2, rect.3)),
            palette.selection
        ),
        "selection highlight must include the code fragment after {separator:?}"
    );
}

fn code_run_glyph_x_bounds(
    canvas: &Canvas,
    (left, top, right, bottom): (usize, usize, usize, usize),
    background: u32,
    inline_code_background: u32,
) -> Option<(usize, usize)> {
    let mut glyph_left = right.min(canvas.width());
    let mut glyph_right = left.min(canvas.width());
    for y in top..bottom.min(canvas.height()) {
        for x in left..right.min(canvas.width()) {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            if pixel != background && pixel != inline_code_background {
                glyph_left = glyph_left.min(x);
                glyph_right = glyph_right.max(x.saturating_add(1));
            }
        }
    }
    (glyph_left < glyph_right).then_some((glyph_left, glyph_right))
}

fn inline_code_link_node() -> UiNode {
    inline_code_link_node_with_code_text(CODE_LINK_TEXT)
}

fn inline_code_link_node_with_code_text(code_link_text: &str) -> UiNode {
    Text::new(format!("prefix{code_link_text}suffix"))
        .text_role("heading-3")
        .text_spans(vec![
            UiTextSpan::plain("prefix "),
            UiTextSpan {
                text: code_link_text.to_owned(),
                style: UiTextSpanStyle {
                    inline_code: true,
                    ..UiTextSpanStyle::default()
                },
                link_target: LINK_TARGET.to_owned(),
            },
            UiTextSpan::plain(" suffix"),
        ])
        .into()
}

fn inline_code_style(metrics: UiTreeTextMetrics, palette: UiTreeCanvasPalette) -> RichTextStyle {
    RichTextStyle::new(metrics.font_size, palette.link).monospace(true)
}

fn expected_rich_line(
    renderer: &TextRenderer,
    metrics: UiTreeTextMetrics,
    palette: UiTreeCanvasPalette,
) -> Vec<RichTextLineSpan> {
    let heading_style = RichTextStyle::new(metrics.font_size, palette.text);
    vec![
        renderer.rich_line_span("prefix ", heading_style),
        renderer.rich_line_span(CODE_LINK_TEXT, inline_code_style(metrics, palette)),
        renderer.rich_line_span(" suffix", heading_style),
    ]
}

fn link_color_mask(
    canvas: &Canvas,
    color: u32,
    rect: UiTreeHitRect,
    max_row: Option<usize>,
) -> Vec<bool> {
    (rect.y..rect.y.saturating_add(rect.height))
        .enumerate()
        .flat_map(|(row, y)| {
            (rect.x..rect.x.saturating_add(rect.width)).map(move |x| {
                x < canvas.width()
                    && y < canvas.height()
                    && max_row.is_none_or(|last_row| row <= last_row)
                    && canvas.pixels()[y * canvas.width() + x] == color
            })
        })
        .collect()
}

fn glyph_mask_summary(
    mask: &[bool],
    width: usize,
) -> (usize, Option<(usize, usize, usize, usize)>) {
    let mut count = 0;
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    let mut max_x = 0;
    let mut max_y = 0;
    for (index, painted) in mask.iter().enumerate() {
        if !painted {
            continue;
        }
        count += 1;
        let x = index % width;
        let y = index / width;
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let bounds = (count > 0).then_some((min_x, min_y, max_x, max_y));
    (count, bounds)
}
