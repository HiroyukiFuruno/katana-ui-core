use super::*;

#[test]
fn composition_checks_generic_grapheme_ranges_before_converting_to_bytes()
-> Result<(), EguiTextSurfaceError> {
    let context = egui::Context::default();
    for (start, end, valid) in [
        (1, 2, false),
        (0, 2, false),
        (2, 0, false),
        (0, 1, true),
        (1, 1, true),
    ] {
        let mut text_area = TextArea::new("invalid-selection").value("あ");
        let target = text_area.state_id().clone();
        let selected = text_area.apply_action(&UiAction::cursor_selection(target, end, start, end));
        assert!(selected.handled);
        let mut surface = TextSurface::new(TextSurfaceProps::new(
            text_area,
            UiTextSpan::emoji_marked_spans("あ", Default::default()),
            TextSurfaceViewport::new(0, 0, SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32),
        ));
        let composition = surface.apply_action(TextSurfaceAction::TextArea(
            TextAreaAction::composition(TextAreaCompositionPhase::Update, "X", 1),
        ));
        assert!(composition.handled);

        let mut adapter = EguiTextSurfaceAdapter::default();
        let output = run_frame(&context, &mut adapter, &mut surface, Vec::new())?;
        assert_eq!("あ", surface.state().text_area.value);
        assert_eq!(
            output.record.frame.preedit.is_some(),
            valid,
            "{start}..{end}"
        );
    }
    Ok(())
}
