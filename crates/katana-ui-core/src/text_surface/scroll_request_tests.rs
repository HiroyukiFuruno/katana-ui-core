use super::{
    TextSurface, TextSurfaceGraphemeBox, TextSurfaceLayout, TextSurfacePresentation,
    TextSurfaceProps, TextSurfaceScrollAlignment, TextSurfaceScrollRequest,
    TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestRejection,
    TextSurfaceScrollRequestResult, TextSurfaceScrollRequestToken, TextSurfaceScrollTarget,
    TextSurfaceViewport,
};

use crate::atom::{TextArea, TextAreaAction, TextAreaCompositionPhase};

use crate::render_model::UiRect;

const GRAPHEME_WIDTH: u32 = 12;

const GRAPHEME_ADVANCE: i32 = GRAPHEME_WIDTH as i32;

const LINE_HEIGHT: u32 = 20;

const LINE_ADVANCE: i32 = LINE_HEIGHT as i32;

const DEFERRED_CONTENT_COLUMNS: u32 = 4;

const DEFERRED_SCROLL_COLUMNS: u32 = 5;

const COMPOSITION_CARET: usize = 3;

fn deferred_scroll_boxes(text: &str) -> Vec<TextSurfaceGraphemeBox> {
    vec![
        TextSurfaceGraphemeBox {
            grapheme_index: 0,
            byte_start: 0,
            byte_end: "日".len(),
            bounds: UiRect::new(0, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 1,
            byte_start: "日".len(),
            byte_end: "日本".len(),
            bounds: UiRect::new(GRAPHEME_ADVANCE, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 2,
            byte_start: "日本".len(),
            byte_end: "日本語".len(),
            bounds: UiRect::new(GRAPHEME_ADVANCE * 2, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 3,
            byte_start: "日本語".len(),
            byte_end: "日本語 ".len(),
            bounds: UiRect::new(GRAPHEME_ADVANCE * 3, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 4,
            byte_start: "日本語 ".len(),
            byte_end: "日本語 ⭐️".len(),
            bounds: UiRect::new(GRAPHEME_ADVANCE * 4, 0, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 5,
            byte_start: "日本語 ⭐️\n".len(),
            byte_end: "日本語 ⭐️\n次".len(),
            bounds: UiRect::new(0, LINE_ADVANCE, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
        TextSurfaceGraphemeBox {
            grapheme_index: 6,
            byte_start: "日本語 ⭐️\n次".len(),
            byte_end: text.len(),
            bounds: UiRect::new(GRAPHEME_ADVANCE, LINE_ADVANCE, GRAPHEME_WIDTH, LINE_HEIGHT),
        },
    ]
}

fn assert_request_resolves_after_scroll_bounds(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    viewport: UiRect,
    request: &TextSurfaceScrollRequest,
) {
    surface.synchronize_scroll_bounds(
        UiRect::new(
            0,
            0,
            GRAPHEME_WIDTH * DEFERRED_SCROLL_COLUMNS,
            LINE_HEIGHT * 2,
        ),
        viewport,
    );
    assert_eq!(
        Some(TextSurfaceScrollRequestResult::Acknowledged(
            TextSurfaceScrollRequestAcknowledgement {
                token: request.token.clone(),
                target_bounds: Some(UiRect::new(
                    0,
                    LINE_ADVANCE,
                    GRAPHEME_WIDTH * 2,
                    LINE_HEIGHT,
                )),
                scroll_x: 0,
                scroll_y: LINE_ADVANCE,
            }
        )),
        surface.resolve_controlled_scroll_request(layout, viewport)
    );
}

fn assert_invalid_request_preserves_scroll_position(
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    viewport: UiRect,
) {
    let before_invalid = (surface.state().scroll_x, surface.state().scroll_y);
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("invalid-utf8-boundary"),
        TextSurfaceScrollTarget::ByteOffset {
            byte_offset: "日".len() + 1,
        },
        TextSurfaceScrollAlignment::Nearest,
    ));
    assert!(surface.synchronize_presentation(presentation));
    assert_eq!(
        Some(TextSurfaceScrollRequestResult::Rejected {
            token: TextSurfaceScrollRequestToken::new("invalid-utf8-boundary"),
            reason: TextSurfaceScrollRequestRejection::InvalidUtf8Boundary,
        }),
        surface.resolve_controlled_scroll_request(layout, viewport)
    );
    assert_eq!(
        before_invalid,
        (surface.state().scroll_x, surface.state().scroll_y)
    );
}

#[path = "scroll_request_tests/scroll_controlled_assert.rs"]
mod scroll_controlled_assert;
