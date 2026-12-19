use super::*;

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

pub(super) fn inline_code_renderers(theme: ThemeSnapshot) -> (TextRenderer, UiTreeCanvasRenderer) {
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

pub(super) fn assert_bidi_inline_code_separator(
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

pub(super) fn bidi_inline_code_root(separator: &str) -> UiNode {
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

pub(super) fn inline_code_link_node() -> UiNode {
    inline_code_link_node_with_code_text(CODE_LINK_TEXT)
}

pub(super) fn inline_code_link_node_with_code_text(code_link_text: &str) -> UiNode {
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

pub(super) fn inline_code_style(
    metrics: UiTreeTextMetrics,
    palette: UiTreeCanvasPalette,
) -> RichTextStyle {
    RichTextStyle::new(metrics.font_size, palette.link).monospace(true)
}

pub(super) fn expected_rich_line(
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
