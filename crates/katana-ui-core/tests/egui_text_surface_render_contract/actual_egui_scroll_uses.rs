use super::*;

#[test]
fn actual_egui_scroll_uses_one_coordinate_system_for_gutter_annotation_selection_caret_and_accesskit()
 {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目";
    let third_line_start = "一行目\n二行目\n".len();
    let third_line_end = third_line_start + "三行目".len();
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("scroll-coordinate-system").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
        )
        .annotation(TextSurfaceAnnotation::new(
            "third-line-annotation",
            katana_ui_core::text_selection::UiTextSelectionRange::new(8, 11),
            "review-marker",
            TextSurfaceAnnotationStyle::Underline,
        ))
        .annotation(TextSurfaceAnnotation::new(
            "third-line-outline",
            katana_ui_core::text_selection::UiTextSelectionRange::new(8, 11),
            "review-outline",
            TextSurfaceAnnotationStyle::Outline,
        ))
        .annotation(TextSurfaceAnnotation::new(
            "third-line-fill",
            katana_ui_core::text_selection::UiTextSelectionRange::new(8, 11),
            "review-fill",
            TextSurfaceAnnotationStyle::Fill,
        ))
        .gutter(
            TextSurfaceGutter::new(GUTTER_WIDTH)
                .row(TextSurfaceGutterRow::new(0, "1").visual_role("first-line"))
                .row(TextSurfaceGutterRow::new(1, "2").visual_role("second-line"))
                .row(TextSurfaceGutterRow::new(2, "3").visual_role("third-line")),
        ),
    );
    let _ = surface.apply_action(TextSurfaceAction::TextArea(
        katana_ui_core::atom::TextAreaAction::Select(katana_ui_core::atom::TextAreaSelection {
            start: third_line_start,
            end: third_line_end,
        }),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = run_frame(&context, &mut adapter, &mut surface, Vec::new())
        .expect("the initial scroll-coordinate surface did not render");

    let mut render_result = None;
    let mut full_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            events: vec![egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 4_000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            }],
            ..egui::RawInput::default()
        },
        |ui| {
            render_result = Some(adapter.show(ui, &mut surface, &raster_style(), &paint_style()));
        },
    );
    full_output.textures_delta.clear();
    let rendered = render_result
        .expect("the scrolled coordinate-system surface did not produce a result")
        .expect("the scrolled coordinate-system surface did not render");
    let frame = &rendered.record.frame;
    let viewport = frame.viewport_bounds;
    assert!(surface.state().scroll_y > 0);

    let gutter = frame
        .gutter
        .iter()
        .find(|row| row.logical_row == 2)
        .expect("the visible third line did not expose its gutter row");
    assert_eq!(viewport.y, gutter.bounds.y);
    assert_eq!("third-line", gutter.visual_role);
    let annotation = frame
        .annotations
        .iter()
        .find(|annotation| annotation.id == "third-line-annotation")
        .expect("the visible third line did not expose its annotation");
    assert!(!annotation.rects.is_empty());
    assert!(annotation.rects.iter().all(|bounds| bounds.y == viewport.y));
    assert!(!frame.selection.rects.is_empty());
    assert!(
        frame
            .selection
            .rects
            .iter()
            .all(|bounds| bounds.y == viewport.y)
    );
    assert_eq!(viewport.y, frame.selection.caret.y);

    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the scrolled coordinate-system surface did not emit an AccessKit update");
    };
    let text_run = update
        .nodes
        .iter()
        .map(|(_, node)| node)
        .find(|node| {
            node.role() == egui::accesskit::Role::TextRun && node.value() == Some("三行目")
        })
        .expect("the visible third line did not expose an AccessKit TextRun");
    let bounds = text_run
        .bounds()
        .expect("the visible third-line AccessKit TextRun did not expose bounds");
    assert_eq!(f64::from(viewport.y), bounds.y0);
    assert!(bounds.y1 <= f64::from(viewport.y.saturating_add_unsigned(viewport.height)));
}
