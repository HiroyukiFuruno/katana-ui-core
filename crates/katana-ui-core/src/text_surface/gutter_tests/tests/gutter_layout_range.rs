use super::*;

#[test]
fn gutter_reuses_line_box_geometry_and_emits_only_typed_generic_events() {
    let (mut surface, layout) = gutter_surface_and_layout();
    let frame = surface.frame(&layout);
    let row = surface.apply_action(TextSurfaceAction::ActivateGutterRow { logical_row: 0 });
    let marker = surface.apply_action(TextSurfaceAction::ActivateGutterMarker {
        logical_row: 1,
        marker_id: "marker.two".to_string(),
    });

    assert_gutter_frame_and_events(&frame, &row, &marker);
}

pub(super) fn gutter_surface_and_layout() -> (TextSurface, TextSurfaceLayout) {
    let text_area = TextArea::new("editor").value("a\nb");
    let surface = TextSurface::new(
        TextSurfaceProps::new(
            text_area,
            vec![UiTextSpan::plain("a\nb")],
            TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
        )
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(
                    TextSurfaceGutterRow::new(0, "1")
                        .accessibility_label("line one")
                        .accessibility_description("active line")
                        .visual_role("active-line"),
                )
                .row(
                    TextSurfaceGutterRow::new(1, "2")
                        .marker_id("marker.two")
                        .accessibility_label("line two"),
                ),
        ),
    );
    let layout = TextSurfaceLayout::from_grapheme_boxes(
        "raster:gutter:1",
        UiRect::new(TEXT_ORIGIN_X, 0, GRAPHEME_WIDTH * 2, LINE_HEIGHT * 2),
        "a\nb",
        vec![
            grapheme_box(0, 0, 1, TEXT_ORIGIN_X, 0),
            grapheme_box(1, 1, 2, TEXT_ORIGIN_X + GRAPHEME_WIDTH as i32, 0),
            grapheme_box(2, 2, 3, TEXT_ORIGIN_X, LINE_HEIGHT as i32),
        ],
    );
    (surface, layout)
}

pub(super) fn assert_gutter_frame_and_events(
    frame: &TextSurfaceFrameRecord,
    row: &TextSurfaceActionOutcome,
    marker: &TextSurfaceActionOutcome,
) {
    assert_eq!(2, frame.gutter.len());
    assert_eq!("active-line", frame.gutter[0].visual_role);
    assert_eq!(
        Some("active line".to_string()),
        frame.gutter[0].accessibility_description
    );
    assert_eq!(
        UiRect::new(0, 0, GUTTER_WIDTH, LINE_HEIGHT),
        frame.gutter[0].bounds
    );
    assert_eq!(
        UiRect::new(0, LINE_HEIGHT as i32, GUTTER_WIDTH, LINE_HEIGHT),
        frame.gutter[1].bounds
    );
    assert!(matches!(
        row.events.as_slice(),
        [TextSurfaceEvent::GutterRowActivated { logical_row: 0 }]
    ));
    assert!(matches!(
        marker.events.as_slice(),
        [TextSurfaceEvent::GutterMarkerActivated { logical_row: 1, marker_id }]
            if marker_id == "marker.two"
    ));
}

#[test]
fn automatic_range_marker_resolves_current_utf8_layout_by_priority_and_input_order()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "日本語\n⭐️\nthird";
    let gutter = priority_range_gutter();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("editor").value(source),
        vec![UiTextSpan::plain(source)],
        TextSurfaceViewport::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
    ));
    let mut presentation =
        super::super::super::TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(gutter);
    surface.synchronize_presentation(presentation);
    let frame = surface.frame(&priority_range_layout(source));
    assert_priority_marker_frame(&frame)?;
    Ok(())
}

pub(super) fn priority_range_layout(source: &str) -> TextSurfaceLayout {
    TextSurfaceLayout::from_grapheme_boxes(
        "range",
        UiRect::new(TEXT_ORIGIN_X, 0, 80, 60),
        source,
        vec![
            grapheme_box(0, 0, "日".len(), TEXT_ORIGIN_X, 0),
            grapheme_box(
                1,
                "日本語\n".len(),
                "日本語\n⭐️".len(),
                TEXT_ORIGIN_X,
                LINE_HEIGHT as i32,
            ),
            grapheme_box(
                2,
                "日本語\n⭐️\n".len(),
                source.len(),
                TEXT_ORIGIN_X,
                (LINE_HEIGHT * 2) as i32,
            ),
        ],
    )
}

pub(super) fn range_marker() -> TextSurfaceAutomaticGutterRangeOverride {
    TextSurfaceAutomaticGutterRangeOverride {
        byte_start: "日本語\n".len(),
        byte_end: "日本語\n⭐️".len(),
        start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
        marker_id: "range.marker".to_string(),
        priority: 1,
        accessibility_label: "range marker".to_string(),
        accessibility_description: None,
        visual_role: "attention".to_string(),
        icon: Some(UiIconProps::new(
            "<svg viewBox=\"0 0 8 8\"><path d=\"M1 1h6v6z\"/></svg>",
        )),
    }
}

pub(super) fn grapheme_box(
    grapheme_index: usize,
    byte_start: usize,
    byte_end: usize,
    x: i32,
    y: i32,
) -> TextSurfaceGraphemeBox {
    TextSurfaceGraphemeBox {
        grapheme_index,
        byte_start,
        byte_end,
        bounds: UiRect::new(x, y, GRAPHEME_WIDTH, LINE_HEIGHT),
    }
}
