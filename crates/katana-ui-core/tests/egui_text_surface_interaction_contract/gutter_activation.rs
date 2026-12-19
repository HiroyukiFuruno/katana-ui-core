use super::*;

#[test]
fn actual_egui_automatic_gutter_active_hover_state_tracks_caret_controlled_hover_scroll_and_source_replacement()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "一行目\n⭐️\n三行目\n四行目\n五行目\n六行目";
    let source_marker_start = source.find("⭐️").expect("marker source text must exist");
    let marker = TextSurfaceAutomaticGutterRangeOverride {
        byte_start: source_marker_start,
        byte_end: source_marker_start + "⭐️".len(),
        start_anchor: TextSurfaceGutterRangeStartAnchor::ContainingLine,
        marker_id: "gutter.star-marker".to_string(),
        priority: 10,
        accessibility_label: "スター行 marker".to_string(),
        accessibility_description: Some("marker line for raw input proof".to_string()),
        visual_role: "star-marker".to_string(),
        icon: Some(UiIconProps::new(
            "<svg viewBox=\"0 0 8 8\"><path fill=\"#E53935\" d=\"M0 0h4v8H0z\"/><path fill=\"#1E88E5\" d=\"M4 0h4v8H4z\"/></svg>",
        )),
    };
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("controlled-gutter-proof").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32 * 2),
    ));
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter =
        Some(TextSurfaceAutomaticGutterPresentation::new().override_range(marker.clone()));
    if let Some(gutter) = presentation.automatic_gutter.as_mut() {
        gutter.hovered_rows = vec![1, 1, 99];
    }
    assert!(surface.synchronize_presentation(presentation));

    let paint_style = {
        let mut style = paint_style();
        style.gutter_paints = vec![
            TextSurfaceGutterPaint::new("star-marker", TEXT_COLOR)
                .background([48, 64, 88, 255])
                .active_background([90, 130, 190, 220])
                .hovered_background([70, 110, 170, 220]),
        ];
        style
    };

    let initial = run_frame_with_paint_style(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        &paint_style,
    )?;
    assert!(initial.record.frame.layout_identity.contains("⭐️"));
    assert!(
        initial.record.frame.content_bounds.height > initial.record.frame.viewport_bounds.height,
        "wheel proof requires content taller than the fixed surface viewport"
    );
    let initial_row = initial
        .record
        .frame
        .gutter
        .iter()
        .find(|row| row.logical_row == 1)
        .expect("初期フレームに marker row があるはず");
    assert!(initial_row.hovered);
    assert!(!initial_row.active);
    assert_eq!(
        1,
        initial
            .record
            .frame
            .gutter
            .iter()
            .filter(|row| row.hovered)
            .count(),
        "controlled hover input must be deduplicated"
    );
    assert!(
        initial
            .record
            .frame
            .gutter
            .iter()
            .all(|row| row.logical_row != 99),
        "invalid controlled hover rows must not synthesize a gutter row"
    );

    let first_row = initial
        .record
        .frame
        .gutter
        .iter()
        .find(|row| row.logical_row == 0)
        .expect("automatic gutter must expose the first KUC-derived row");
    let focus_point = egui::pos2(
        initial.record.frame.viewport_bounds.x as f32 + 1.0,
        first_row.bounds.y as f32 + first_row.bounds.height as f32 / 2.0,
    );
    let _ = run_frame_with_paint_style(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(focus_point),
            pointer_button(focus_point, true),
        ],
        &paint_style,
    )?;
    let _ = run_frame_with_paint_style(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(focus_point),
            pointer_button(focus_point, false),
        ],
        &paint_style,
    )?;
    let focused = run_frame_with_paint_style(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        &paint_style,
    )?;
    assert!(surface.state().text_area.focused);
    assert!(focused.record.frame.accessibility.root.focused);
    activate_marker::activate_marker(&context, &mut adapter, &mut surface, &paint_style)?;
    replace_marker_source::replace_marker_source(
        &context,
        &mut adapter,
        &mut surface,
        &paint_style,
        source,
    )
}
