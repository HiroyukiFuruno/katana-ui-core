use super::{
    TextSurface, TextSurfaceAccessibilityActionKind, TextSurfaceAccessibilityLabels,
    TextSurfaceAccessibilityTarget, TextSurfaceAction, TextSurfaceFrameRecord,
    TextSurfaceGraphemeBox, TextSurfaceGutter, TextSurfaceGutterRow, TextSurfaceLayout,
    TextSurfaceProps, TextSurfaceViewport,
};

use crate::accessibility::AccessibilityRole;

use crate::atom::{TextArea, TextAreaAction, TextAreaSelection};

use crate::render_model::{UiRect, UiTextSpan};

use crate::text_selection::UiTextSelectionRange;

use unicode_segmentation::UnicodeSegmentation;

const VIEWPORT_WIDTH: u32 = 320;

const VIEWPORT_HEIGHT: u32 = 120;

const LINE_HEIGHT: u32 = 20;

const GRAPHEME_WIDTH: u32 = 12;

const GUTTER_WIDTH: u32 = 24;

const TEXT_ORIGIN_X: i32 = GUTTER_WIDTH as i32;

const CONTENT_WIDTH: u32 = 96;

#[test]
fn explicit_surface_bounds_drive_root_and_context_accessibility_bounds() {
    let text = "日本語 ⭐️";
    let surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("editor").value(text),
            vec![UiTextSpan::plain(text)],
            TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
        )
        .accessibility_label("編集領域")
        .context_target_label("選択範囲のコンテキスト"),
    );
    let surface_bounds = UiRect::new(8, 12, 240, 96);
    let viewport_bounds = UiRect::new(32, 12, 216, 96);
    let frame = surface.frame_with_bounds(&layout(text), surface_bounds, viewport_bounds);

    assert_eq!(surface_bounds, frame.surface_bounds);
    assert_eq!(viewport_bounds, frame.viewport_bounds);
    assert_eq!(surface_bounds, frame.accessibility.root.bounds);
    assert_eq!(
        Some(surface_bounds),
        frame
            .accessibility
            .context_target
            .map(|target| target.bounds),
    );
}

fn layout(text: &str) -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "raster:accessibility:1",
        UiRect::new(TEXT_ORIGIN_X, 0, CONTENT_WIDTH, LINE_HEIGHT),
        text,
        text.grapheme_indices(true)
            .enumerate()
            .map(|(index, (byte_start, grapheme))| TextSurfaceGraphemeBox {
                grapheme_index: index,
                byte_start,
                byte_end: byte_start + grapheme.len(),
                bounds: UiRect::new(
                    TEXT_ORIGIN_X + i32::try_from(index).unwrap_or(0) * GRAPHEME_WIDTH as i32,
                    0,
                    GRAPHEME_WIDTH,
                    LINE_HEIGHT,
                ),
            })
            .collect(),
    )
}

#[path = "accessibility_tests/accessibility_labels_actions.rs"]
mod accessibility_labels_actions;
