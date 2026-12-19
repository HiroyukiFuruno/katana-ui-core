use super::*;

#[test]
fn fragment_slices_require_global_and_local_utf8_boundaries() {
    assert_eq!(Some(0..2), fragment_slice_range("abc", "bc", &(1..3), 1),);
    assert_eq!(
        None,
        fragment_slice_range("あ", "あ", &(1..3), 0),
        "the global range must start at a character boundary",
    );
    assert_eq!(
        None,
        fragment_slice_range("abc", "あ", &(1..3), 1),
        "the source span range must end at a character boundary",
    );
    assert_eq!(
        None,
        fragment_slice_range("abc", "bc", &(0..1), 1),
        "the fragment must remain within its source span",
    );
}

#[test]
fn split_grapheme_fragments_share_a_shaping_group() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let fragments = vec![
        positioned_fragment(0, "e", 0..1),
        positioned_fragment(1, "\u{0301}", 1..3),
    ];

    let groups = split_shaping_groups(fragments, SpanTextRenderers::new(&renderer, &renderer));

    assert_eq!(1, groups.len());
    assert_eq!(2, groups[0].len());
}

#[test]
fn zwj_fragments_share_a_shaping_group() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let fragments = vec![
        positioned_fragment(0, "\u{1f469}", 0..4),
        positioned_fragment(1, "\u{200d}", 4..7),
        positioned_fragment(2, "\u{1f4bb}", 7..11),
    ];

    let groups = split_shaping_groups(fragments, SpanTextRenderers::new(&renderer, &renderer));

    assert_eq!(1, groups.len());
    assert_eq!(3, groups[0].len());
}

#[test]
fn whitespace_bounded_span_uses_renderer_visible_bounds() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let mut fragment = positioned_fragment(0, " code ", 0..6);
    fragment.width = 64;
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

    let (start, end) =
        fragment.visible_part_bounds(SpanTextRenderers::new(&renderer, &renderer), metrics, false);

    assert!(start <= end);
}

#[test]
fn combined_grapheme_fragments_keep_individual_visual_geometry() {
    let facade = UiCoreFacade::new(ThemeSnapshot::dark());
    let renderer = TextRenderer::load(&facade, "body");
    let code_renderer = TextRenderer::load(&facade, "code").with_raster_config(
        PlatformTextRasterConfig::default(),
        PlatformTextFaceSelection::CandidateChain,
    );
    let line = combined_grapheme_line();
    let metrics = UiTreeTextMetrics::for_node(&UiNode::new(UiNodeKind::Text, "fixture"));

    let positioned = visual_span_positions(
        SpanTextRenderers::new(&renderer, &code_renderer),
        &line,
        metrics,
        0,
    )
    .expect("mixed bidi/code line must use visual span geometry");
    let base = positioned
        .iter()
        .find(|span| span.line_span_index == 1)
        .expect("base fragment geometry");
    let combining = positioned
        .iter()
        .find(|span| span.line_span_index == 2)
        .expect("combining fragment geometry");

    assert_combined_fragments_are_visually_distinct(base, combining);
}

pub(super) fn combined_grapheme_line() -> Vec<UiTextSpan> {
    vec![
        UiTextSpan::plain("\u{05d0}"),
        UiTextSpan {
            text: "e".to_owned(),
            style: UiTextSpanStyle {
                underline: true,
                highlight: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
        UiTextSpan {
            text: "\u{0301}".to_owned(),
            style: UiTextSpanStyle::default(),
            link_target: "https://example.test/combining".to_owned(),
        },
        UiTextSpan {
            text: "x".to_owned(),
            style: UiTextSpanStyle {
                inline_code: true,
                ..UiTextSpanStyle::default()
            },
            link_target: String::new(),
        },
    ]
}

pub(super) fn positioned_fragment(
    line_span_index: usize,
    text: &str,
    source_range: Range<usize>,
) -> PositionedSpan {
    PositionedSpan {
        line_span_index,
        shaping_run_index: 0,
        shaping_run_x: 0,
        span: UiTextSpan::plain(text),
        x: 0,
        width: 0,
        bidi_context: None,
        resolved_rtl: false,
        source_span_range: source_range.clone(),
        source_range,
    }
}
