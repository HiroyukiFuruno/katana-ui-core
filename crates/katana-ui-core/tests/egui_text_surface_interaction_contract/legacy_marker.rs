use super::*;

#[test]
fn actual_legacy_marker_without_icon_activates_from_the_whole_gutter_row()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "marker row";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("legacy-marker").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        )
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(TextSurfaceGutterRow::new(0, "1").marker_id("legacy-marker")),
        ),
    );

    let first = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let gutter = first
        .record
        .frame
        .gutter
        .first()
        .expect("legacy marker gutter row must render");
    assert_eq!(Some("legacy-marker"), gutter.marker_id.as_deref());
    assert!(gutter.marker_bounds.is_none());
    let logical_row = gutter.logical_row;
    let point = center_bounds(gutter.bounds);
    let (hover, press, activated) =
        complete_primary_click(&context, &mut adapter, &mut surface, point)?;
    assert_no_gutter_activation(&hover);
    assert_no_gutter_activation(&press);

    assert!(activated.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::GutterMarkerActivated {
            logical_row: row,
            marker_id,
        } if *row == logical_row && marker_id == "legacy-marker"
    )));
    Ok(())
}
