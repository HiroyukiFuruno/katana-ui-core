use super::*;

#[test]
fn invalid_controlled_scroll_request_preserves_actual_raw_input_interaction_and_raster_state()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "一行目 日本語\n⭐️ 二行目\n三行目\n四行目\n五行目\n六行目";
    let viewport = TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCROLL_SCREEN_HEIGHT as u32)
        .scroll_offset(0, LINE_HEIGHT as i32);
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("invalid-controlled-scroll").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        viewport,
    ));
    let screen = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(SCREEN_WIDTH, SCROLL_SCREEN_HEIGHT),
    );
    let initial =
        run_frame_with_screen_rect(&context, &mut adapter, &mut surface, Vec::new(), screen)?;
    let point = center_bounds(initial.record.frame.viewport_bounds);
    let _ = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, true)],
        screen,
    )?;
    let _ = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(point, false)],
        screen,
    )?;
    let preedit = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな⭐️".to_string(),
            active_range_chars: None,
        })],
        screen,
    )?;
    let before = surface.state().clone();
    assert!(before.text_area.focused);
    assert_eq!(
        Some("かな⭐️"),
        preedit
            .record
            .frame
            .preedit
            .as_ref()
            .map(|value| value.text.as_str())
    );
    assert!(before.scroll_y > 0);

    let invalid_offset = source
        .find("⭐️")
        .expect("VS16 source offset")
        .saturating_add(1);
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.scroll_request = Some(TextSurfaceScrollRequest::new(
        TextSurfaceScrollRequestToken::new("invalid-utf8-boundary"),
        TextSurfaceScrollTarget::ByteOffset {
            byte_offset: invalid_offset,
        },
        TextSurfaceScrollAlignment::Nearest,
    ));
    assert!(surface.synchronize_presentation(presentation));
    let (full_output, invalid) = run_frame_with_full_output_and_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        screen,
    )?;

    let rejection = TextSurfaceEvent::ScrollRequestRejected {
        token: TextSurfaceScrollRequestToken::new("invalid-utf8-boundary"),
        reason: TextSurfaceScrollRequestRejection::InvalidUtf8Boundary,
    };
    assert_eq!(std::slice::from_ref(&rejection), invalid.events.as_slice());
    assert_eq!(
        std::slice::from_ref(&rejection),
        invalid.artifact.events.as_slice()
    );
    assert_eq!(before.text_area, surface.state().text_area);
    assert_eq!(before.pointer_anchor, surface.state().pointer_anchor);
    assert_eq!(before.scroll_x, surface.state().scroll_x);
    assert_eq!(before.scroll_y, surface.state().scroll_y);
    assert_eq!(before.scroll_bounds, surface.state().scroll_bounds);
    assert_eq!(preedit.record.frame, invalid.record.frame);
    assert_eq!(
        preedit.record.raster_identity,
        invalid.record.raster_identity
    );
    assert_eq!(preedit.record.texture_bounds, invalid.record.texture_bounds);
    assert_eq!(
        preedit.record.placeholder_raster_identity,
        invalid.record.placeholder_raster_identity
    );
    assert_eq!(
        preedit.record.placeholder_texture_bounds,
        invalid.record.placeholder_texture_bounds
    );
    assert_eq!(preedit.record.hit_target, invalid.record.hit_target);
    assert_eq!(preedit.record.layers, invalid.record.layers);
    assert_eq!(preedit.record.scroll_request, None);
    assert_eq!(
        invalid.record.scroll_request,
        Some(
            katana_ui_core::text_surface::TextSurfaceScrollRequestResult::Rejected {
                token: TextSurfaceScrollRequestToken::new("invalid-utf8-boundary"),
                reason: TextSurfaceScrollRequestRejection::InvalidUtf8Boundary,
            }
        )
    );
    assert_eq!(preedit.artifact.paint_plan, invalid.artifact.paint_plan);
    assert_ne!(
        preedit.artifact.frame_record_hash,
        invalid.artifact.frame_record_hash
    );
    assert_eq!(
        preedit.artifact.paint_plan_hash,
        invalid.artifact.paint_plan_hash
    );
    assert_eq!(invalid.record, invalid.artifact.record);
    let accesskit = full_output
        .platform_output
        .accesskit_update
        .expect("invalid request frame must publish AccessKit");
    assert!(accesskit.nodes.iter().any(|(node_id, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput && *node_id == accesskit.focus
    }));
    Ok(())
}
