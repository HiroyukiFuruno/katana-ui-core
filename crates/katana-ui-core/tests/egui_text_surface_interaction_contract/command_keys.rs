use super::*;

#[test]
fn real_egui_enter_uses_the_text_surface_submit_key_contract() -> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));

    let submit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(egui::Key::Enter, egui::Modifiers::default())],
    )?;

    assert!(
        submit
            .events
            .contains(&TextSurfaceEvent::TextArea(TextAreaEvent::Submit(
                "日本語 ⭐️".to_string()
            )))
    );
    assert!(
        !submit
            .events
            .contains(&TextSurfaceEvent::TextArea(TextAreaEvent::InsertNewline))
    );
    assert_eq!("日本語 ⭐️", surface.state().text_area.value);
    Ok(())
}

#[test]
fn actual_egui_input_policy_suppresses_command_keys_before_text_selection()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let _ = surface.apply_action(katana_ui_core::text_surface::TextSurfaceAction::SetFocus(
        true,
    ));
    let selection = surface.state().text_area.selection;
    let output = run_frame_with_policy(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(egui::Key::ArrowDown, egui::Modifiers::default())],
        &EguiTextSurfaceInputPolicy::default().suppress(EguiTextSurfaceKey::ArrowDown),
    )?;

    assert!(
        !output
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
    );
    assert_eq!(selection, surface.state().text_area.selection);
    Ok(())
}
