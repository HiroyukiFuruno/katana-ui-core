use super::*;

#[test]
fn controlled_automatic_gutter_handles_input_crossing_a_digit_boundary()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = (1..=9)
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("controlled-gutter-digit-boundary").value(text.clone()),
        UiTextSpan::emoji_marked_spans(&text, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, 900),
    ));
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    assert!(surface.synchronize_presentation(presentation));

    let compact_style = TextSurfaceRasterStyle::new(
        FontToken {
            name: "compact-editor".to_string(),
            family: FontFamily::Monospace,
            size: 80.0,
            weight: FONT_WEIGHT,
        },
        TEXT_COLOR,
        72.0,
    );
    let initial = run_frame_with_raster_style(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        &compact_style,
    )?;
    let first_row = initial
        .record
        .frame
        .gutter
        .first()
        .expect("nine-line source must expose its first gutter row");
    let point = egui::pos2(
        initial
            .record
            .frame
            .viewport_bounds
            .x
            .saturating_add_unsigned(initial.record.frame.viewport_bounds.width) as f32
            - 10.0,
        first_row.bounds.y as f32 + first_row.bounds.height as f32 / 2.0,
    );
    let _ = run_frame_with_raster_style(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, true), pointer_button(point, false)],
        &compact_style,
    )?;
    let end = surface.state().text_area.value.len();
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: end, end },
    )));
    let updated = run_frame_with_raster_style(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Text("\n10".to_string())],
        &compact_style,
    )?;

    assert_eq!(surface.state().text_area.value.lines().count(), 10);
    assert!(surface.state().text_area.value.contains("10"));
    assert!(
        updated.record.frame.viewport_bounds.x > initial.record.frame.viewport_bounds.x,
        "value={:?} selection={:?} initial={:?} updated={:?} initial_rows={:?} updated_rows={:?}",
        surface.state().text_area.value,
        surface.state().text_area.selection,
        initial.record.frame.viewport_bounds,
        updated.record.frame.viewport_bounds,
        initial
            .record
            .frame
            .gutter
            .iter()
            .map(|row| row.display_label.as_str())
            .collect::<Vec<_>>(),
        updated
            .record
            .frame
            .gutter
            .iter()
            .map(|row| row.display_label.as_str())
            .collect::<Vec<_>>()
    );
    assert!(
        updated.record.frame.viewport_bounds.width < initial.record.frame.viewport_bounds.width,
        "initial={:?} updated={:?}",
        initial.record.frame.viewport_bounds,
        updated.record.frame.viewport_bounds
    );
    assert!(!updated.record.frame.layout_identity.is_empty());
    Ok(())
}
