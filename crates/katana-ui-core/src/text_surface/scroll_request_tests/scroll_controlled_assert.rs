use super::*;

#[test]
fn controlled_scroll_rejections_are_typed_and_leave_scroll_offsets_unchanged() {
    let text = "日本⭐️A";
    let layout = TextSurfaceLayout::from_grapheme_boxes(
        "scroll-request",
        UiRect::new(0, 0, GRAPHEME_WIDTH * 4, LINE_HEIGHT),
        text,
        vec![
            grapheme_box(0, 0, "日".len(), 0),
            grapheme_box(1, "日".len(), "日本".len(), GRAPHEME_ADVANCE),
            grapheme_box(2, "日本".len(), "日本⭐️".len(), GRAPHEME_ADVANCE * 2),
            grapheme_box(3, "日本⭐️".len(), text.len(), GRAPHEME_ADVANCE * 3),
        ],
    );
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll-request").value(text),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT).scroll_offset(0, 7),
    ));
    surface.synchronize_scroll_bounds(
        UiRect::new(0, 0, GRAPHEME_WIDTH * 4, LINE_HEIGHT),
        UiRect::new(0, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT),
    );
    let before = (surface.state().scroll_x, surface.state().scroll_y);
    assert_rejected_scroll_requests(&mut surface, &layout, before);
}

pub(super) fn assert_rejected_scroll_requests(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    before: (i32, i32),
) {
    for (token, target, reason) in [
        (
            "invalid-boundary",
            TextSurfaceScrollTarget::ByteOffset {
                byte_offset: "日本".len().saturating_add(1),
            },
            TextSurfaceScrollRequestRejection::InvalidUtf8Boundary,
        ),
        (
            "invalid-range",
            TextSurfaceScrollTarget::ByteRange {
                byte_start: "日本⭐️".len(),
                byte_end: "日本".len(),
            },
            TextSurfaceScrollRequestRejection::InvalidByteRange,
        ),
        (
            "missing-row",
            TextSurfaceScrollTarget::LogicalRow { logical_row: 1 },
            TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        ),
    ] {
        let mut presentation = TextSurfacePresentation::from_props(surface.props());
        presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
            TextSurfaceScrollRequestToken::new(token),
            target,
            TextSurfaceScrollAlignment::Nearest,
        ));
        assert!(surface.synchronize_presentation(presentation));
        assert_eq!(
            Some(TextSurfaceScrollRequestResult::Rejected {
                token: TextSurfaceScrollRequestToken::new(token),
                reason,
            }),
            surface.resolve_controlled_scroll_request(
                layout,
                UiRect::new(0, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT),
            )
        );
        assert_eq!(before, (surface.state().scroll_x, surface.state().scroll_y));
    }
}

pub(super) fn grapheme_box(
    grapheme_index: usize,
    byte_start: usize,
    byte_end: usize,
    x: i32,
) -> super::super::TextSurfaceGraphemeBox {
    super::super::TextSurfaceGraphemeBox {
        grapheme_index,
        byte_start,
        byte_end,
        bounds: UiRect::new(x, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
    }
}

#[test]
fn controlled_scroll_request_defers_until_bounds_then_resolves_the_same_token() {
    let (mut surface, layout, viewport, request) = deferred_scroll_fixture();
    assert_request_defers_without_scroll_bounds(&mut surface, &layout, viewport);
    assert_request_resolves_after_scroll_bounds(&mut surface, &layout, viewport, &request);
    assert_invalid_request_preserves_scroll_position(&mut surface, &layout, viewport);
}

pub(super) fn deferred_scroll_fixture() -> (
    TextSurface,
    TextSurfaceLayout,
    UiRect,
    TextSurfaceScrollRequest,
) {
    let text = "日本語 ⭐️\n次行";
    let layout = deferred_scroll_layout(text);
    let viewport = UiRect::new(0, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT);
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll-request-defer").value(text),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT),
    ));
    let _ = surface.apply_action(super::super::TextSurfaceAction::SetFocus(true));
    let _ = surface.apply_action(super::super::TextSurfaceAction::TextArea(
        TextAreaAction::composition(
            TextAreaCompositionPhase::Update,
            "入力中 ⭐️",
            COMPOSITION_CARET,
        ),
    ));
    let request = TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("defer-then-resolve"),
        TextSurfaceScrollTarget::LogicalRow { logical_row: 1 },
        TextSurfaceScrollAlignment::Start,
    );
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.scroll_request = Some(request.clone());
    assert!(surface.synchronize_presentation(presentation));
    (surface, layout, viewport, request)
}

pub(super) fn deferred_scroll_layout(text: &str) -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "scroll-request-defer",
        UiRect::new(
            0,
            0,
            GRAPHEME_WIDTH * DEFERRED_CONTENT_COLUMNS,
            LINE_HEIGHT * 2,
        ),
        text,
        deferred_scroll_boxes(text),
    )
}

pub(super) fn assert_request_defers_without_scroll_bounds(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    viewport: UiRect,
) {
    let before_defer = surface.state().clone();
    assert_eq!(
        None,
        surface.resolve_controlled_scroll_request(layout, viewport)
    );
    assert_eq!(before_defer, surface.state().clone());
}
