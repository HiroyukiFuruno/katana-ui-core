use super::*;

const GUTTER_WIDTH: u32 = 24;
const CONTENT_WIDTH: u32 = 76;

pub(super) fn gutter_surface() -> TextSurface {
    TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("gutter-event").value("line"),
            Vec::new(),
            TextSurfaceViewport::new(0, 0, 100, TEST_SURFACE_HEIGHT),
        )
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(TextSurfaceGutterRow::new(0, "1").marker_id("marker")),
        ),
    )
}

pub(super) fn gutter_layout() -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "gutter-event-layout",
        UiRect::new(GUTTER_WIDTH as i32, 0, CONTENT_WIDTH, TEST_SURFACE_HEIGHT),
        "line",
        vec![TextSurfaceGraphemeBox {
            grapheme_index: 0,
            byte_start: 0,
            byte_end: 4,
            bounds: UiRect::new(GUTTER_WIDTH as i32, 0, 30, TEST_SURFACE_HEIGHT),
        }],
    )
}
