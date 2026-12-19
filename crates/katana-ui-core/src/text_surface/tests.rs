use super::{
    TextSurface, TextSurfaceAction, TextSurfaceAnnotation, TextSurfaceAnnotationStyle,
    TextSurfaceEvent, TextSurfaceLayout, TextSurfaceProps, TextSurfaceViewport,
};

use crate::atom::{TextArea, TextAreaAction, TextAreaCompositionPhase, TextAreaSelection};

use crate::render_model::{UiRect, UiTextSpan};

const TEST_VIEWPORT_WIDTH: u32 = 640;

const TEST_VIEWPORT_HEIGHT: u32 = 320;

const TEST_GRAPHEME_WIDTH: u32 = 10;

const TEST_LINE_HEIGHT: u32 = 20;

#[test]
fn annotations_use_one_layout_and_sort_by_priority_then_input_order() {
    let text_area = TextArea::new("editor").value("ab");
    let surface = TextSurface::new(
        TextSurfaceProps::new(
            text_area,
            vec![UiTextSpan::plain("ab")],
            TextSurfaceViewport::new(0, 0, TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT),
        )
        .annotation(
            TextSurfaceAnnotation::new(
                "second",
                crate::text_selection::UiTextSelectionRange::new(1, 2),
                "secondary",
                TextSurfaceAnnotationStyle::Underline,
            )
            .priority(2),
        )
        .annotation(
            TextSurfaceAnnotation::new(
                "first",
                crate::text_selection::UiTextSelectionRange::new(0, 1),
                "primary",
                TextSurfaceAnnotationStyle::Fill,
            )
            .priority(2),
        )
        .annotation(TextSurfaceAnnotation::new(
            "low",
            crate::text_selection::UiTextSelectionRange::new(0, 2),
            "low",
            TextSurfaceAnnotationStyle::Outline,
        )),
    );
    let layout = TextSurfaceLayout::from_grapheme_boxes(
        "raster:annotation:1",
        UiRect::new(0, 0, 20, TEST_LINE_HEIGHT),
        "ab",
        vec![grapheme_box(0, 0, 1, 0), grapheme_box(1, 1, 2, 10)],
    );

    let frame = surface.frame(&layout);

    assert_annotation_order(&frame);
}

fn assert_annotation_order(frame: &super::TextSurfaceFrameRecord) {
    assert_eq!(
        vec!["second", "first", "low"],
        frame
            .annotations
            .iter()
            .map(|annotation| annotation.id.as_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        vec![UiRect::new(10, 0, 10, TEST_LINE_HEIGHT)],
        frame.annotations[0].rects
    );
}

#[path = "tests/frame_surface_are.rs"]
mod frame_surface_are;
use frame_surface_are::grapheme_box;
