use super::*;

#[test]
fn paragraph_link_hit_uses_the_wrapped_second_line() {
    let root = UiNode::from(
        Text::new("A very long docs")
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![
                UiTextSpan::plain("A very long "),
                UiTextSpan {
                    text: "docs".to_string(),
                    style: Default::default(),
                    link_target: "https://example.test/docs".to_string(),
                },
            ]),
    );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 120,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert_eq!("https://example.test/docs", hits[0].action.payload);
    assert_eq!(45, hits[0].rect.y);
    assert!(hits[0].rect.x < 120, "second-line hit={:?}", hits[0].rect);
    assert!(hits[0].rect.height <= 34);
    let rendered_line_center = (hits[0].rect.x + hits[0].rect.width / 2, 45 + 17);
    let legacy_first_line_center = (rendered_line_center.0, 11 + 17);
    assert!(
        rendered_line_center.1 >= hits[0].rect.y
            && rendered_line_center.1 < hits[0].rect.y + hits[0].rect.height,
        "the link's drawn second-line center must be clickable: hit={:?}",
        hits[0].rect
    );
    assert!(
        legacy_first_line_center.1 < hits[0].rect.y,
        "the obsolete single-line location must not remain clickable: hit={:?}",
        hits[0].rect
    );
}

#[test]
fn wrapped_link_segments_keep_their_shared_navigation_action() {
    let target = "https://example.test/documentation";
    let root = UiNode::from(
        Text::new("documentationdocumentationdocumentation")
            .text_role("paragraph")
            .wrap(UiTextWrapMode::Wrap)
            .text_spans(vec![UiTextSpan {
                text: "documentationdocumentationdocumentation".to_string(),
                style: Default::default(),
                link_target: target.to_string(),
            }]),
    );

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 7,
            y: 11,
            width: 120,
            height: 160,
            scroll_y: 0.0,
        },
    );

    assert!(hits.len() >= 2, "wrapped link hits={hits:?}");
    assert!(hits.iter().all(|hit| hit.action.payload == target));
    assert!(hits.windows(2).all(|pair| pair[0].rect.y < pair[1].rect.y));
}

#[test]
fn wrapped_link_hit_uses_scroll_area_clip_for_the_visible_drawn_line() {
    let (root, hits) = clipped_wrapped_link_hits();
    assert_visible_wrapped_link_hit(&hits);
    assert_visible_wrapped_link_is_drawn(&root, &hits);
}

pub(super) fn clipped_wrapped_link_hits() -> (UiNode, Vec<UiTreeHostActionHit>) {
    let root = UiNode::new(UiNodeKind::ScrollArea, "")
        .scroll_area(UiScrollAreaProps {
            viewport_width: CLIPPED_VIEWPORT_WIDTH,
            viewport_height: CLIPPED_VIEWPORT_HEIGHT,
            offset_y: CLIPPED_OFFSET_Y,
            content_height: CLIPPED_CONTENT_HEIGHT,
            ..UiScrollAreaProps::default()
        })
        .child(UiNode::from(
            Text::new("documentationdocumentationdocumentation")
                .text_role("paragraph")
                .wrap(UiTextWrapMode::Wrap)
                .text_spans(vec![UiTextSpan {
                    text: "documentationdocumentationdocumentation".to_string(),
                    style: Default::default(),
                    link_target: "https://example.test/documentation".to_string(),
                }]),
        ));

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: CLIPPED_AREA_X,
            y: CLIPPED_AREA_Y,
            width: CLIPPED_VIEWPORT_WIDTH as usize,
            height: CLIPPED_VIEWPORT_HEIGHT as usize,
            scroll_y: 0.0,
        },
    );

    (root, hits)
}

pub(super) fn assert_visible_wrapped_link_is_drawn(root: &UiNode, hits: &[UiTreeHostActionHit]) {
    const CANVAS_WIDTH: usize = 140;
    const CANVAS_HEIGHT: usize = 56;
    const AREA_X: usize = 7;
    const AREA_Y: usize = 11;
    const AREA_WIDTH: usize = 120;
    const AREA_HEIGHT: usize = 34;
    let theme = ThemeSnapshot::dark();
    let palette = UiTreeCanvasPalette::from_theme(&theme);
    let mut canvas = Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT, palette.background);
    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        root,
        UiTreeRenderArea {
            x: AREA_X,
            y: AREA_Y,
            width: AREA_WIDTH,
            height: AREA_HEIGHT,
            scroll_y: 0.0,
        },
    );
    let glyph_top = canvas
        .pixels()
        .chunks(canvas.width())
        .position(|row| row.iter().any(|pixel| *pixel != palette.background))
        .kuc_expect("the clipped second line must draw glyph pixels");
    assert!(glyph_top >= hits[0].rect.y && glyph_top < hits[0].rect.y + hits[0].rect.height);
}

pub(super) fn assert_visible_wrapped_link_hit(hits: &[UiTreeHostActionHit]) {
    assert_eq!(1, hits.len(), "only the second drawn line is visible");
    assert_eq!(
        11, hits[0].rect.y,
        "scroll clipping maps document y=34 to viewport y=11"
    );
    assert_eq!(34, hits[0].rect.height);
}
