use super::*;

#[test]
fn actual_raw_input_controlled_focus_requests_are_idempotent_and_artifacted()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let source = "一行目 日本語 ⭐️\n二行目\n三行目\n四行目\n五行目";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("controlled-focus").value(source),
        UiTextSpan::emoji_marked_spans(source, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SURFACE_HEIGHT as u32)
            .scroll_offset(0, LINE_HEIGHT as i32),
    ));

    let _ = run_frame(&context, &mut adapter, &mut surface, Vec::new(), false)?;
    let mut focus = TextSurfacePresentation::from_props(surface.props());
    focus.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("focus-1"),
        true,
    ));
    assert!(surface.synchronize_presentation(focus));
    let (full_output, issued) = run_frame(&context, &mut adapter, &mut surface, Vec::new(), false)?;
    assert!(issued.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::FocusRequestAcknowledged(value)
            if value.token.as_str() == "focus-1" && value.focused
    )));
    assert!(issued.artifact.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::FocusRequestAcknowledged(value)
            if value.token.as_str() == "focus-1" && value.focused
    )));
    assert!(issued.record.focus_request.is_some());
    assert!(!issued.record.frame.accessibility.root.focused);
    assert_eq!(issued.record, issued.artifact.record);
    assert_eq!(64, issued.artifact.frame_record_hash.len());
    assert_eq!(64, issued.artifact.paint_plan_hash.len());
    let accesskit = full_output
        .platform_output
        .accesskit_update
        .expect("focus request frame must publish AccessKit");
    assert!(
        accesskit
            .nodes
            .iter()
            .any(|(_, node)| { node.role() == egui::accesskit::Role::MultilineTextInput })
    );

    let focused = run_frame(&context, &mut adapter, &mut surface, Vec::new(), false)?.1;
    assert!(focused.record.frame.accessibility.root.focused);
    assert!(
        focused
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::FocusChanged(true)))
    );
    let before = surface.state().clone();
    let preedit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "入力中⭐️".to_string(),
            active_range_chars: None,
        })],
        false,
    )?
    .1;
    assert_eq!(source, surface.state().text_area.value);
    assert_eq!(
        before.text_area.selection,
        surface.state().text_area.selection
    );
    assert_eq!(
        Some("入力中⭐️"),
        preedit
            .record
            .frame
            .preedit
            .as_ref()
            .map(|value| value.text.as_str())
    );
    let preedit_raster_identity = preedit.record.raster_identity.clone();
    let preedit_texture_bounds = preedit.record.texture_bounds;

    let outside = egui::pos2(12.0, SURFACE_HEIGHT + 16.0);
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(outside, true)],
        true,
    )?;
    let user_blur = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(outside, false)],
        true,
    )?
    .1;
    assert!(
        user_blur
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::FocusChanged(false)))
    );
    assert!(!surface.state().text_area.focused);
    let after_user_blur = surface.state().clone();

    let same = TextSurfacePresentation::from_props(surface.props());
    let _ = surface.synchronize_presentation(same);
    let same_token = run_frame(&context, &mut adapter, &mut surface, Vec::new(), true)?.1;
    assert!(
        !same_token
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::FocusRequestAcknowledged(_)))
    );
    assert!(!same_token.record.frame.accessibility.root.focused);
    assert_eq!(after_user_blur.text_area, surface.state().text_area);
    assert_eq!(after_user_blur.scroll_x, surface.state().scroll_x);
    assert_eq!(after_user_blur.scroll_y, surface.state().scroll_y);

    let mut replacement = TextSurfacePresentation::from_props(surface.props());
    replacement.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("focus-2"),
        true,
    ));
    assert!(surface.synchronize_presentation(replacement));
    let focus_again = run_frame(&context, &mut adapter, &mut surface, Vec::new(), true)?.1;
    assert!(focus_again.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::FocusRequestAcknowledged(value)
            if value.token.as_str() == "focus-2" && value.focused
    )));
    let focused_again = run_frame(&context, &mut adapter, &mut surface, Vec::new(), true)?.1;
    assert!(focused_again.record.frame.accessibility.root.focused);

    let mut blur = TextSurfacePresentation::from_props(surface.props());
    blur.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("blur-1"),
        false,
    ));
    assert!(surface.synchronize_presentation(blur));
    let blur_issued = run_frame(&context, &mut adapter, &mut surface, Vec::new(), true)?.1;
    assert!(blur_issued.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::FocusRequestAcknowledged(value)
            if value.token.as_str() == "blur-1" && !value.focused
    )));
    let blurred = run_frame(&context, &mut adapter, &mut surface, Vec::new(), true)?.1;
    assert!(!blurred.record.frame.accessibility.root.focused);
    assert_eq!(source, surface.state().text_area.value);
    assert_eq!(
        after_user_blur.text_area.selection,
        surface.state().text_area.selection
    );
    assert_eq!(after_user_blur.scroll_x, surface.state().scroll_x);
    assert_eq!(after_user_blur.scroll_y, surface.state().scroll_y);
    assert_eq!(
        Some("入力中⭐️"),
        blurred
            .record
            .frame
            .preedit
            .as_ref()
            .map(|value| value.text.as_str())
    );
    assert_eq!(preedit_raster_identity, blurred.record.raster_identity);
    assert_eq!(preedit_texture_bounds, blurred.record.texture_bounds);
    Ok(())
}
