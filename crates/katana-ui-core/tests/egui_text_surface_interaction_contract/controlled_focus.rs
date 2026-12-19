use super::*;

#[test]
fn controlled_text_surface_sync_preserves_raw_input_ime_focus_scroll_and_accesskit()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("controlled-surface").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
        )
        .accessibility_label("controlled surface"),
    );
    let initial = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let point = center_bounds(initial.record.frame.viewport_bounds);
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
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 4_000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        }],
    )?;
    assert!(surface.state().text_area.focused);
    assert!(surface.state().scroll_y > 0);
    let preedit_value = "かな⭐️👩‍💻";
    let preedit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: preedit_value.to_string(),
            active_range_chars: None,
        })],
    )?;
    assert_eq!(
        preedit
            .record
            .frame
            .preedit
            .as_ref()
            .map(|value| value.text.as_str()),
        Some(preedit_value)
    );
    let scroll_y = surface.state().scroll_y;
    let external_value = "一行目\n二行目\nかな⭐️👩‍💻".to_string();
    let mut presentation = TextSurfacePresentation::from_props(surface.props());
    presentation.value = external_value.clone();
    presentation.spans = UiTextSpan::emoji_marked_spans(&external_value, Default::default());
    assert!(surface.synchronize_presentation(presentation));
    let (full_output, synchronized) =
        run_frame_with_full_output(&context, &mut adapter, &mut surface, Vec::new())?;
    assert!(surface.state().text_area.focused);
    assert_eq!(surface.state().scroll_y, scroll_y);
    assert_eq!(
        synchronized
            .record
            .frame
            .preedit
            .as_ref()
            .map(|value| value.text.as_str()),
        Some(preedit_value)
    );
    assert!(synchronized.record.frame.accessibility.root.focused);
    assert_eq!(
        synchronized.record.frame.accessibility.root.label.as_str(),
        "controlled surface"
    );
    let update = full_output
        .platform_output
        .accesskit_update
        .expect("controlled synchronized surface must emit AccessKit");
    assert!(update.nodes.iter().any(|(node_id, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput && *node_id == update.focus
    }));
    let committed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
    )?;
    assert_eq!(
        surface.state().text_area.value.match_indices("⭐️").count(),
        2,
        "external value and IME commit must both preserve VS16"
    );
    assert!(committed.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::ImeCommit(value)) if value == "⭐️"
    )));
    assert!(committed.record.frame.layout_identity.contains("⭐️"));
    Ok(())
}
