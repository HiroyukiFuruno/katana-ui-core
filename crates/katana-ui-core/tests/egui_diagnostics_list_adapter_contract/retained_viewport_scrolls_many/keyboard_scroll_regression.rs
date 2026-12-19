use super::*;

pub(super) fn assert_keyboard_scroll_regression(
    context: &egui::Context,
    adapter: &mut EguiDiagnosticsListAdapter,
    diagnostics: &mut DiagnosticsList,
) -> Result<(), String> {
    let before_keyboard = adapter.scroll_y();
    for step in 0..8 {
        let focus_before = context.memory(|memory| memory.focused());
        let (_, events) = frame_at_pointer(
            context,
            adapter,
            diagnostics,
            vec![egui::Event::Key {
                key: egui::Key::ArrowDown,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        )?;
        assert!(
            events
                .iter()
                .any(|event| { matches!(event, DiagnosticsListEvent::DiagnosticSelected { .. }) }),
            "keyboard step {step} must select a diagnostic: events={events:?}, focus_before={focus_before:?}, focus_after={:?}",
            context.memory(|memory| memory.focused())
        );
    }
    assert!(adapter.scroll_y() > before_keyboard);
    Ok(())
}
