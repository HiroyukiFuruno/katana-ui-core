use super::*;

#[test]
fn root_text_link_hit_uses_the_same_scrolled_line_origin_as_glyph_drawing() {
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let root = root_link();
    let area = UiTreeRenderArea {
        x: AREA_X,
        y: AREA_Y,
        width: AREA_WIDTH,
        height: LINE_HEIGHT,
        scroll_y: LINE_HEIGHT as f32,
    };
    let renderer = UiTreeCanvasRenderer::new(theme);
    let hits = renderer.host_action_hit_rects(&root, area);
    let viewport_hits = renderer.viewport_host_action_hit_rects(&root, area);
    let document_hits = renderer.document_host_action_hit_rects(&root, area);

    assert_scrolled_line_contract(&hits, &viewport_hits, &document_hits);
    assert_scrolled_line_renders(&renderer, &root, area, palette.background, &hits);
    assert_complete_link_contract(&renderer, &root, area, palette.background);
}

pub(super) fn assert_scrolled_line_contract(
    hits: &[UiTreeHostActionHit],
    viewport_hits: &[UiTreeHostActionHit],
    document_hits: &[UiTreeHostActionHit],
) {
    assert_eq!(
        1,
        hits.len(),
        "only the second line is visible after scroll"
    );
    assert_eq!(0, hits[0].rect.y, "visible_line_y rebases document row 34");
    assert_eq!(LINE_HEIGHT, hits[0].rect.height);
    assert_eq!(1, viewport_hits.len());
    assert_eq!(
        AREA_Y, viewport_hits[0].rect.y,
        "viewport adds its y origin once"
    );
    assert!(
        document_hits.iter().any(|hit| hit.rect.y == LINE_HEIGHT),
        "document hits retain the visible line's source row: {document_hits:?}"
    );
}

pub(super) fn assert_scrolled_line_renders(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
    background: u32,
    hits: &[UiTreeHostActionHit],
) {
    let mut canvas = Canvas::new(AREA_WIDTH + AREA_X, LINE_HEIGHT, background);
    renderer.render(&mut canvas, root, area);
    let glyph_top = canvas
        .pixels()
        .chunks(canvas.width())
        .position(|row| row.iter().any(|pixel| *pixel != background))
        .kuc_expect("the visible wrapped line must draw glyph pixels");
    assert!(
        glyph_top >= hits[0].rect.y && glyph_top < (hits[0].rect.y + hits[0].rect.height),
        "glyph row {glyph_top} must lie inside the link hit={:?}",
        hits[0].rect
    );
}

pub(super) fn assert_complete_link_contract(
    renderer: &UiTreeCanvasRenderer,
    root: &UiNode,
    area: UiTreeRenderArea,
    background: u32,
) {
    let complete_area = UiTreeRenderArea {
        y: 0,
        height: COMPLETE_AREA_HEIGHT,
        scroll_y: 0.0,
        ..area
    };
    let all_visible_hits = renderer.host_action_hit_rects(root, complete_area);
    let document_hits = renderer.document_host_action_hit_rects(root, complete_area);
    assert_eq!(all_visible_hits, document_hits);
    assert!(
        all_visible_hits.len() >= 2,
        "wrapped link hits={all_visible_hits:?}"
    );
    assert!(
        all_visible_hits
            .iter()
            .all(|hit| hit.action.label == LINK_TEXT),
        "split source span must retain its original action: {all_visible_hits:?}"
    );
    let mut canvas = Canvas::new(AREA_WIDTH + AREA_X, COMPLETE_AREA_HEIGHT, background);
    renderer.render(&mut canvas, root, complete_area);
    for hit in &document_hits {
        assert!(
            hit_has_glyph(&canvas, background, hit),
            "document hit must cover its rendered glyph row: {hit:?}"
        );
    }
}

#[test]
fn scrolled_link_hit_keeps_the_action_for_its_second_same_url_source_span() {
    let root = UiNode::from(
        Text::new("Foo\nBar")
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![
                link_span(FIRST_LABEL),
                UiTextSpan::plain("\n"),
                link_span(SECOND_LABEL),
            ]),
    );
    let area = UiTreeRenderArea {
        x: 0,
        y: 0,
        width: AREA_WIDTH,
        height: LINE_HEIGHT,
        scroll_y: LINE_HEIGHT as f32,
    };
    let renderer = UiTreeCanvasRenderer::new(ThemeSnapshot::dark());

    let visible_hits = renderer.host_action_hit_rects(&root, area);
    let document_hits = renderer.document_host_action_hit_rects(&root, area);

    assert_eq!(vec![SECOND_LABEL], action_labels(&visible_hits));
    assert_eq!(
        vec![FIRST_LABEL, SECOND_LABEL],
        action_labels(&document_hits)
    );
    assert_eq!(LINE_HEIGHT, document_hits[1].rect.y);
}

pub(super) fn root_link() -> UiNode {
    UiNode::from(
        Text::new(LINK_TEXT)
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![UiTextSpan {
                text: LINK_TEXT.to_owned(),
                style: Default::default(),
                link_target: LINK_TARGET.to_owned(),
            }]),
    )
}

pub(super) fn hit_has_glyph(canvas: &Canvas, background: u32, hit: &UiTreeHostActionHit) -> bool {
    let top = hit.rect.y;
    let bottom = hit.rect.y + hit.rect.height;
    let left = hit.rect.x;
    let right = hit.rect.x + hit.rect.width;
    (top..bottom)
        .any(|y| (left..right).any(|x| canvas.pixels()[y * canvas.width() + x] != background))
}
