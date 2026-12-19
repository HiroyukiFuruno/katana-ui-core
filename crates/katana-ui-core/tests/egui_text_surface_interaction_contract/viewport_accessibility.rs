use super::*;

#[test]
fn actual_egui_viewport_measurement_with_pointer_focus_preserves_scroll_ime_accesskit()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目\n四行目\n五行目";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("viewport-measurement-pointer").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, 1, 1),
        )
        .adapter_measured_viewport(),
    );
    let screen_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 64.0));
    let initial = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        screen_rect,
    )?;
    let focus_point = center_bounds(initial.record.frame.viewport_bounds);

    let focused = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(focus_point),
            pointer_button(focus_point, true),
            pointer_button(focus_point, false),
        ],
        screen_rect,
    )?;
    assert!(focused.record.frame.accessibility.root.focused);
    assert!(
        focused.record.frame.surface_bounds.width > 1,
        "focus frame should use measured width"
    );
    assert!(
        focused.record.frame.surface_bounds.height > 1,
        "focus frame should use measured height"
    );
    let scrolled = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(focus_point),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, SCROLL_DELTA_Y),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ],
        screen_rect,
    )?;

    assert!(
        scrolled
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::Scrolled { .. }))
    );
    let scrolled_y = surface.state().scroll_y;
    assert!(scrolled_y > 0);
    assert!(scrolled.record.frame.surface_bounds.width > 1);
    assert!(scrolled.record.frame.surface_bounds.height > 1);
    assert_eq!(scrolled.record.frame.surface_bounds.width, 640);
    assert_eq!(scrolled.record.frame.surface_bounds.height, 64);
    assert_eq!(scrolled.record.frame.viewport_bounds.width, 640);
    assert_eq!(scrolled.record.frame.viewport_bounds.height, 64);
    assert_eq!(surface.props().viewport.width, 640);
    assert_eq!(surface.props().viewport.height, 64);

    let (compact_full, preedit) = run_frame_with_full_output_and_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな⭐️".to_string(),
            active_range_chars: None,
        })],
        screen_rect,
    )?;

    let preedit_frame = preedit
        .record
        .frame
        .preedit
        .as_ref()
        .expect("the resized text surface did not expose its IME preedit frame");
    assert_eq!(preedit_frame.text, "かな⭐️");
    assert_eq!(preedit.record.frame.surface_bounds.width, 640);
    assert_eq!(preedit.record.frame.surface_bounds.height, 64);
    assert_eq!(preedit.record.frame.viewport_bounds.width, 640);
    assert_eq!(preedit.record.frame.viewport_bounds.height, 64);
    let compact_accesskit = compact_full
        .platform_output
        .accesskit_update
        .expect("adapter measured viewport should emit AccessKit");
    assert!(compact_accesskit.nodes.iter().any(|(node_id, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput
            && *node_id == compact_accesskit.focus
    }));
    assert!(preedit.record.frame.accessibility.root.focused);

    Ok(())
}
