use super::*;

#[test]
fn actual_egui_scrolled_pointer_hit_test_and_ime_commit_share_one_surface_layout()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let text = "一行目\n二行目\n三行目";
    let third_line_start = "一行目\n二行目\n".len();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll-pointer-ime").value(text),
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
    let visible_line_start = egui::pos2(
        scrolled.record.frame.viewport_bounds.x as f32 + 1.0,
        scrolled.record.frame.viewport_bounds.y as f32 + 1.0,
    );
    let pressed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(visible_line_start, true)],
    )?;
    let released = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(visible_line_start, false)],
    )?;

    assert!(pressed.events.iter().chain(&released.events).any(|event| {
        matches!(
            event,
            TextSurfaceEvent::SelectionChanged {
                selection_start,
                selection_end,
            } if *selection_start == third_line_start && *selection_end == third_line_start
        )
    }));
    assert_eq!(third_line_start, surface.state().text_area.selection.start);
    assert_eq!(third_line_start, surface.state().text_area.selection.end);
    assert_eq!(
        scrolled.record.frame.viewport_bounds,
        released.record.frame.viewport_bounds
    );

    let preedit = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "⭐️".to_string(),
            active_range_chars: None,
        })],
    )?;
    let Some(preedit_frame) = preedit.record.frame.preedit else {
        panic!("the pointer-selected scrolled text surface did not expose its IME preedit");
    };
    assert!(
        preedit_frame.caret.y >= preedit.record.frame.viewport_bounds.y
            && preedit_frame.caret.y
                < preedit
                    .record
                    .frame
                    .viewport_bounds
                    .y
                    .saturating_add(preedit.record.frame.viewport_bounds.height as i32)
    );
    let committed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![egui::Event::Ime(egui::ImeEvent::Commit("⭐️".to_string()))],
    )?;

    assert_eq!("一行目\n二行目\n⭐️三行目", surface.state().text_area.value);
    assert!(committed.events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::EmojiInput { grapheme_count: 1 })
    )));
    Ok(())
}
