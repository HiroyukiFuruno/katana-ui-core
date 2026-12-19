use super::*;

#[test]
fn controlled_scroll_requests_are_layout_resolved_idempotent_and_artifacted()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "一行目 日本語\n⭐️ 二行目\n三行目\n四行目\n五行目";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("controlled-scroll").value(source),
            UiTextSpan::emoji_marked_spans(source, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCROLL_SCREEN_HEIGHT as u32),
        )
        .gutter(TextSurfaceGutter::new(GUTTER_WIDTH).row(TextSurfaceGutterRow::new(0, "1"))),
    );

    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("logical-row"),
        TextSurfaceScrollTarget::LogicalRow { logical_row: 4 },
        TextSurfaceScrollAlignment::End,
    ));
    assert!(surface.synchronize_presentation(presentation));
    let (accesskit_output, logical_row) = run_frame_with_full_output_and_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    assert!(logical_row.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::ScrollRequestAcknowledged(value) if value.token.as_str() == "logical-row" && value.target_bounds.is_some()
    )));
    assert!(logical_row.artifact.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::ScrollRequestAcknowledged(value)
            if value.token.as_str() == "logical-row" && value.target_bounds.is_some()
    )));
    assert!(matches!(
        logical_row.record.scroll_request,
        Some(katana_ui_core::text_surface::TextSurfaceScrollRequestResult::Acknowledged(_))
    ));
    assert_eq!(logical_row.record, logical_row.artifact.record);
    assert_eq!(64, logical_row.artifact.frame_record_hash.len());
    assert!(logical_row.record.frame.viewport.scroll_y > 0);
    let update = accesskit_output
        .platform_output
        .accesskit_update
        .expect("scroll request frame must publish AccessKit");
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
    );

    let viewport_point = center_bounds(logical_row.record.frame.viewport_bounds);
    let _ = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(viewport_point, true)],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let _ = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(viewport_point, false)],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let mut same_token_presentation = TextSurfacePresentation::from_props(surface.props());
    same_token_presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("logical-row"),
        TextSurfaceScrollTarget::LogicalRow { logical_row: 4 },
        TextSurfaceScrollAlignment::End,
    ));
    assert!(!surface.synchronize_presentation(same_token_presentation));
    let wheel = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(viewport_point),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -LINE_HEIGHT),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
        ),
    )?;
    let (wheel_x, wheel_y) = wheel
        .events
        .iter()
        .find_map(|event| match event {
            TextSurfaceEvent::Scrolled { scroll_x, scroll_y } => Some((*scroll_x, *scroll_y)),
            _ => None,
        })
        .expect("actual RawInput wheel must mutate the KUC scroll state");
    assert_eq!(wheel_x, wheel.record.frame.viewport.scroll_x);
    assert_eq!(wheel_y, wheel.record.frame.viewport.scroll_y);
    assert_ne!(logical_row.record.frame.viewport.scroll_y, wheel_y);
    assert!(
        !wheel
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::ScrollRequestAcknowledged(_)))
    );
    scroll_bytes_and_relative::scroll_bytes_and_relative(
        &context,
        &mut adapter,
        &mut surface,
        source,
    )
}
