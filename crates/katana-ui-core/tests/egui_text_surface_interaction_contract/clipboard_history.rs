use super::*;

#[test]
fn real_egui_pointer_keyboard_scroll_and_clipboard_history_are_typed()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();

    let initial = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let caret = initial.record.frame.selection.caret;
    let content = initial.record.frame.content_bounds;
    let start = egui::pos2(caret.x.saturating_sub(1) as f32, (caret.y + 1) as f32);
    let end = egui::pos2((content.x + 1) as f32, (caret.y + 1) as f32);
    let drag_start = egui::pos2((start.x + end.x) / 2.0, start.y);
    let keyboard_target = initial.keyboard_context_target();
    assert_eq!(
        keyboard_target.selection(),
        initial.record.frame.selection.range
    );
    assert_eq!(
        keyboard_target.viewport_bounds(),
        initial.record.frame.viewport_bounds
    );
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(start, true)],
    )?;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::PointerMoved(drag_start)],
    )?;
    let drag = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::PointerMoved(end)],
    )?;
    let released = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(end, false)],
    )?;

    assert!(
        drag.events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. })),
        "drag events={:?} start={start:?} end={end:?} content={content:?} caret={caret:?}",
        drag.events
    );
    assert!(
        released
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
    );
    let after_release = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::PointerMoved(start)],
    )?;
    assert!(
        !after_release
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. })),
        "release must stop the physical drag"
    );
    let keyboard = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(egui::Key::ArrowRight, egui::Modifiers::default())],
    )?;
    assert!(
        keyboard
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
    );
    let scroll = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![
            egui::Event::PointerMoved(end),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, SCROLL_DELTA_Y),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            },
        ],
    )?;
    assert!(
        scroll
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::Scrolled { .. }))
    );

    let select_all = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(
            egui::Key::A,
            egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        )],
    )?;
    assert!(
        select_all
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
    );
    let before_paste = surface.state().text_area.value.clone();
    let cut = run_frame(&context, &mut adapter, &mut surface, vec![egui::Event::Cut])?;
    assert!(cut.events.contains(&TextSurfaceEvent::ClipboardRequested {
        operation: TextSurfaceClipboardOperation::Cut,
        selection_start: 0,
        selection_end: before_paste.len(),
    }));
    let paste = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Paste("host-owned clipboard value".to_string())],
    )?;
    assert!(
        paste
            .events
            .contains(&TextSurfaceEvent::ClipboardRequested {
                operation: TextSurfaceClipboardOperation::Paste,
                selection_start: 0,
                selection_end: before_paste.len(),
            })
    );
    assert_eq!(before_paste, surface.state().text_area.value);
    let redo = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key_event(
            egui::Key::Z,
            egui::Modifiers {
                command: true,
                shift: true,
                ..egui::Modifiers::default()
            },
        )],
    )?;
    assert!(redo.events.contains(&TextSurfaceEvent::HistoryRequested(
        TextSurfaceHistoryOperation::Redo,
    )));
    Ok(())
}
