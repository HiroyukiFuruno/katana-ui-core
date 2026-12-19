use super::*;

#[test]
fn controlled_automatic_gutter_uses_raw_input_layout_for_scroll_and_accesskit()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目\n四行目\n五行目\n六行目\n七行目\n八行目\n九行目\n十行目\n十一行目\n十二行目";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("controlled-gutter").value(text),
        UiTextSpan::emoji_marked_spans(text, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
    ));
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    assert!(surface.synchronize_presentation(presentation));
    let first = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let point = center_bounds(first.record.frame.viewport_bounds);
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, true)],
    )?;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, false)],
    )?;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Text("追加".to_string())],
    )?;
    let (full_output, scrolled) = run_frame_with_full_output_and_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 4_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        }],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    assert!(surface.state().scroll_y > 0);
    assert!(
        scrolled
            .record
            .frame
            .gutter
            .iter()
            .all(|row| { row.display_label == row.logical_row.saturating_add(1).to_string() })
    );
    for row in &scrolled.record.frame.gutter {
        let target = scrolled
            .record
            .frame
            .accessibility
            .gutter_targets
            .iter()
            .find(|target| target.label.as_str() == row.display_label)
            .expect("automatic gutter row must have a renderer-neutral accessibility target");
        assert_eq!(target.bounds, row.bounds);
    }
    let update = full_output
        .platform_output
        .accesskit_update
        .expect("controlled automatic gutter must emit AccessKit");
    for row in &scrolled.record.frame.gutter {
        let node = update
            .nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| {
                node.role() == egui::accesskit::Role::Button
                    && node.label() == Some(row.display_label.as_str())
            })
            .expect("automatic gutter row must produce an AccessKit button");
        let bounds = node
            .bounds()
            .expect("automatic gutter node must expose bounds");
        assert_eq!(bounds.y0, f64::from(row.bounds.y));
        assert_eq!(
            bounds.y1,
            f64::from(row.bounds.y.saturating_add_unsigned(row.bounds.height))
        );
    }
    Ok(())
}
