use super::*;

#[test]
fn controlled_floating_presentation_uses_actual_raw_input_measurement_and_close_events() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let toolbar = CommandChromeToolbar::new()
        .display_mode(CommandChromeDisplayMode::IconLeading)
        .action(CommandChromeAction::new("controlled", "制御 ⭐️").icon(icon()));
    let mut floating = FloatingCommandToolbar::new_adapter_measured(
        toolbar,
        Rect::new(520, 120, 8, 8),
        Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
    )
    .focus_return_target(UiNodeId::new("controlled-return"));
    assert_eq!(floating.layout_model().panel_size, Size::new(0, 0));
    assert!(
        floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
            Rect::new(520, 120, 8, 8),
            Rect::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
            FloatingCommandToolbarVisibility::Visible,
        ))
    );

    let mut first = None;
    let full = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut first,
    );
    let first = expect_output(first);
    let first_record = first
        .record
        .expect("controlled visible toolbar must render");
    assert!(first_record.panel_bounds.width > 0 && first_record.panel_bounds.height > 0);
    assert_eq!(
        floating.layout_model().panel_size,
        Size::new(
            first_record.panel_bounds.width,
            first_record.panel_bounds.height
        )
    );
    assert!(
        first.events.is_empty(),
        "controlled visibility must not synthesize Opened"
    );
    let update = full
        .platform_output
        .accesskit_update
        .expect("controlled floating toolbar must publish AccessKit");
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("制御 ⭐️")
    }));

    assert!(
        floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
            Rect::new(104, 40, 8, 8),
            Rect::new(0, 0, 160, 100),
            FloatingCommandToolbarVisibility::Visible,
        ))
    );
    let mut resized = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut resized,
    );
    let resized = expect_output(resized);
    let resized_record = resized.record.expect("resized toolbar must render");
    assert!(
        resized.events.is_empty(),
        "controlled frame facts must not reposition by event"
    );
    assert!(resized_record.panel_bounds.x >= 0);
    assert!(
        resized_record
            .panel_bounds
            .x
            .saturating_add_unsigned(resized_record.panel_bounds.width)
            <= 160
    );

    let mut outside = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(egui::pos2(1.0, 1.0), true)],
        &mut outside,
    );
    let outside = expect_output(outside);
    assert!(
        outside
            .events
            .contains(&FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::OutsideClick,
            })
    );
    assert!(
        outside
            .events
            .contains(&FloatingCommandToolbarEvent::FocusReturnRequested {
                target: UiNodeId::new("controlled-return"),
            })
    );

    assert!(
        floating.synchronize_presentation(FloatingCommandToolbarPresentation::new(
            Rect::new(104, 40, 8, 8),
            Rect::new(0, 0, 160, 100),
            FloatingCommandToolbarVisibility::Visible,
        ))
    );
    let mut reopened = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut reopened,
    );
    let reopened = expect_output(reopened);
    assert!(reopened.events.is_empty());
    let mut escaped = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![key_event(egui::Key::Escape)],
        &mut escaped,
    );
    let escaped = expect_output(escaped);
    assert!(
        escaped
            .events
            .contains(&FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::Escape,
            })
    );
    assert!(
        escaped
            .events
            .contains(&FloatingCommandToolbarEvent::FocusReturnRequested {
                target: UiNodeId::new("controlled-return"),
            })
    );
}
