use super::*;

#[test]
fn actual_egui_scroll_shares_coordinates_with_ime_preedit() -> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目";
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll-coordinates").value(text),
        UiTextSpan::emoji_marked_spans(text, Default::default()),
        TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, LINE_HEIGHT as u32),
    ));
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));
    let _ = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let scrolled = run_frame(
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
    assert!(surface.state().scroll_y > 0);

    let preedit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな".to_string(),
            active_range_chars: None,
        })],
    )?;
    let Some(preedit_frame) = preedit.record.frame.preedit else {
        panic!("the scrolled text surface did not expose its IME preedit frame");
    };
    assert_eq!(
        scrolled.record.frame.selection.caret.y,
        preedit_frame.caret.y
    );
    assert_eq!(
        scrolled.record.frame.viewport_bounds,
        preedit.record.frame.viewport_bounds
    );
    Ok(())
}

#[test]
fn actual_egui_viewport_measurement_uses_available_region_and_preserves_interaction_state()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目\n四行目\n五行目\n六行目\n七行目\n八行目\n九行目\n十行目\n";
    let mut surface = TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("viewport-measurement").value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, 1, 1),
        )
        .adapter_measured_viewport(),
    );
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));

    let (compact_full, compact) = run_frame_with_full_output_and_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        Vec::new(),
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 64.0)),
    )?;

    assert!(compact.record.frame.surface_bounds.width > 1);
    assert!(compact.record.frame.surface_bounds.height > 1);
    assert!(compact.record.frame.viewport_bounds.width > 1);
    assert!(compact.record.frame.viewport_bounds.height > 1);
    assert_eq!(compact.record.frame.surface_bounds.width, 640);
    assert_eq!(compact.record.frame.viewport_bounds.width, 640);
    assert_eq!(surface.props().viewport.width, 640);
    assert_eq!(surface.props().viewport.height, 64);
    let compact_accesskit = compact_full
        .platform_output
        .accesskit_update
        .expect("adapter measured viewport should emit AccessKit");
    assert!(compact_accesskit.nodes.iter().any(|(node_id, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput
            && *node_id == compact_accesskit.focus
    }));
    assert!(compact.record.frame.accessibility.root.focused);

    let scrolled = run_frame_with_screen_rect(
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
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 64.0)),
    )?;

    let scrolled_y = surface.state().scroll_y;
    assert!(
        scrolled.events.iter().any(
            |event| matches!(event, TextSurfaceEvent::Scrolled { scroll_y, .. } if *scroll_y > 0)
        ),
        "wheel input should emit a typed scroll event"
    );
    assert!(
        scrolled.record.frame.viewport_bounds.width == compact.record.frame.viewport_bounds.width
    );
    assert_eq!(
        compact.record.frame.viewport_bounds.y,
        scrolled.record.frame.viewport_bounds.y
    );
    assert!(scrolled_y > 0);

    let preedit = run_frame_with_screen_rect(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "かな⭐️".to_string(),
            active_range_chars: None,
        })],
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 64.0)),
    )?;

    let Some(preedit_frame) = preedit.record.frame.preedit else {
        panic!("the resized text surface did not expose its IME preedit frame");
    };
    assert_eq!(preedit_frame.text, "かな⭐️");
    assert_eq!(preedit.record.frame.surface_bounds.width, 640);
    assert_eq!(preedit.record.frame.viewport_bounds.width, 640);
    assert_eq!(surface.props().viewport.width, 640);
    assert_eq!(surface.props().viewport.height, 64);
    assert!(surface.state().text_area.focused);
    assert_eq!(surface.state().scroll_y, scrolled_y);
    Ok(())
}
