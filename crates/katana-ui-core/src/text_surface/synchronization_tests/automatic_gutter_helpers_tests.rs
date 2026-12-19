use super::*;

pub(super) fn layout() -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "rows",
        UiRect::new(GUTTER_X, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
        "a\nb\nc\nd",
        vec![
            TextSurfaceGraphemeBox {
                grapheme_index: 0,
                byte_start: 0,
                byte_end: 1,
                bounds: UiRect::new(32, 0, 8, 16),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 1,
                byte_start: 2,
                byte_end: 3,
                bounds: UiRect::new(32, 16, 8, 16),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 2,
                byte_start: 4,
                byte_end: 5,
                bounds: UiRect::new(32, 32, 8, 16),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 3,
                byte_start: 6,
                byte_end: 7,
                bounds: UiRect::new(32, 48, 8, 16),
            },
        ],
    )
}

pub(super) fn surface() -> TextSurface {
    TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("surface").value("a\nb\nc\nd"),
            Vec::new(),
            TextSurfaceViewport::new(
                0,
                0,
                AUTOMATIC_GUTTER_VIEWPORT_WIDTH,
                AUTOMATIC_GUTTER_VIEWPORT_HEIGHT,
            ),
        )
        .gutter(TextSurfaceGutter::new(GUTTER_ORIGIN_X as u32).automatic_numbered()),
    )
}

pub(super) fn assert_initial(frame: &TextSurfaceFrameRecord) {
    assert_eq!(4, frame.gutter.len());
    assert!(
        frame.gutter[1].active,
        "row containing caret must be active"
    );
    assert!(!frame.gutter[0].active);
    assert!(!frame.gutter[2].active);
    assert!(
        !frame.gutter[0].hovered,
        "hovered row 0 must be ignored by controlled input"
    );
    assert!(frame.gutter[1].hovered, "hovered row 1 must remain hovered");
    assert!(
        frame.accessibility.gutter_targets.iter().all(|target| {
            frame
                .gutter
                .iter()
                .find(|row| {
                    matches!(
                        target.target,
                        TextSurfaceAccessibilityTarget::GutterRow {
                            logical_row
                        } if logical_row == row.logical_row
                    )
                })
                .is_some_and(|row| target.active == row.active && target.hovered == row.hovered)
        }),
        "accessibility rows should mirror gutter active/hover state"
    );
}

pub(super) fn assert_updated(surface: &mut TextSurface, layout: &TextSurfaceLayout) {
    let mut update = TextSurfacePresentation::from_props(surface.props());
    let mut controlled = TextSurfaceAutomaticGutterPresentation::new();
    controlled.hovered_rows = vec![99, 2, 2, 3, 3];
    update.automatic_gutter = Some(controlled);
    assert!(surface.synchronize_presentation(update));
    let moved = surface.frame(layout);

    assert!(!moved.gutter[1].hovered);
    assert!(moved.gutter[2].hovered);
    assert!(moved.gutter[3].hovered);
    assert!(moved.gutter.iter().any(|row| row.hovered));
    assert!(
        moved
            .gutter
            .iter()
            .filter(|row| row.hovered)
            .all(|row| row.logical_row != 99)
    );
    assert_eq!(2, moved.gutter.iter().filter(|row| row.hovered).count());
}

pub(super) fn numbered_layout() -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "rows",
        UiRect::new(
            GUTTER_ORIGIN_X,
            0,
            GUTTER_LAYOUT_WIDTH,
            AUTOMATIC_GUTTER_LAYOUT_HEIGHT,
        ),
        "a\nb\nc",
        vec![
            TextSurfaceGraphemeBox {
                grapheme_index: 0,
                byte_start: 0,
                byte_end: 1,
                bounds: UiRect::new(GUTTER_ORIGIN_X, 0, 8, GUTTER_LINE_HEIGHT),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 1,
                byte_start: 2,
                byte_end: 3,
                bounds: UiRect::new(
                    GUTTER_ORIGIN_X,
                    GUTTER_LINE_HEIGHT as i32,
                    8,
                    GUTTER_LINE_HEIGHT,
                ),
            },
            TextSurfaceGraphemeBox {
                grapheme_index: 2,
                byte_start: 4,
                byte_end: 5,
                bounds: UiRect::new(
                    GUTTER_ORIGIN_X,
                    (GUTTER_LINE_HEIGHT * 2) as i32,
                    8,
                    GUTTER_LINE_HEIGHT,
                ),
            },
        ],
    )
}

const GUTTER_X: i32 = 32;
const VIEWPORT_WIDTH: u32 = 160;
const VIEWPORT_HEIGHT: u32 = 48;
