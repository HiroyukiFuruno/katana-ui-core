use super::*;

#[test]
fn actual_raw_input_shift_f10_requests_the_keyboard_context_target()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let output = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Key {
            key: egui::Key::F10,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                shift: true,
                ..egui::Modifiers::NONE
            },
        }],
    )?;

    let target = output
        .context_target
        .expect("Shift+F10 RawInput must resolve a context target");
    assert_eq!(output.record.frame.selection.range, target.selection());
    assert_eq!(
        output.record.frame.viewport_bounds,
        target.viewport_bounds()
    );
    assert!(output.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::ContextTargetRequested { selection }
            if *selection == output.record.frame.selection.range
    )));
    Ok(())
}

#[test]
fn unfocused_shift_f10_does_not_request_a_context_target() -> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let output = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(
            egui::Key::F10,
            egui::Modifiers {
                shift: true,
                ..egui::Modifiers::NONE
            },
        )],
    )?;
    assert!(output.context_target.is_none());
    assert!(
        !output
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::ContextTargetRequested { .. }))
    );
    Ok(())
}

#[test]
fn parent_disabled_accesskit_context_request_is_inert_then_reenables()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let (initial, _) =
        run_frame_with_full_output(&context, &mut adapter, &mut surface, Vec::new())?;
    let target = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(id, node)| {
                (node.role() == egui::accesskit::Role::MultilineTextInput).then_some(*id)
            })
        })
        .expect("text surface AccessKit node");
    let (_, disabled) = run_frame_with_full_output_and_enabled(
        &context,
        &mut adapter,
        &mut surface,
        show_context_menu_request(target),
        false,
    )?;
    assert!(disabled.context_target.is_none());
    assert!(
        !disabled
            .events
            .iter()
            .any(|value| matches!(value, TextSurfaceEvent::ContextTargetRequested { .. }))
    );
    let (_, enabled) = run_frame_with_full_output_and_enabled(
        &context,
        &mut adapter,
        &mut surface,
        show_context_menu_request(target),
        true,
    )?;
    assert!(enabled.context_target.is_some());
    assert_eq!(
        1,
        enabled
            .events
            .iter()
            .filter(|value| matches!(value, TextSurfaceEvent::ContextTargetRequested { .. }))
            .count()
    );
    Ok(())
}

#[test]
fn clip_excluded_secondary_pointer_does_not_request_a_context_target()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let point = egui::pos2(SCREEN_WIDTH - 8.0, TEXT_Y);
    let output = run_frame_with_clip(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(point),
            secondary_pointer_button(point),
        ],
        egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT),
        ),
    )?;
    assert!(output.context_target.is_none());
    assert!(
        !output
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::ContextTargetRequested { .. }))
    );
    Ok(())
}
