use super::*;

#[test]
fn raw_input_selection_edges_follow_grapheme_boundaries() -> Result<(), Box<dyn std::error::Error>>
{
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut surface = surface("日本語⭐️");
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 9, end: 3 },
    )));
    let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let _ = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key(egui::Key::ArrowLeft)],
    )?;
    assert_eq!(surface.state().text_area.selection.start, 3);
    assert_eq!(surface.state().text_area.selection.end, 3);
    let _ = surface.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 3, end: 9 },
    )));
    let _ = frame(&context, &mut adapter, &mut surface, Vec::new())?;
    let _ = frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![key(egui::Key::ArrowRight)],
    )?;
    assert_eq!(surface.state().text_area.selection.start, 9);
    assert_eq!(surface.state().text_area.selection.end, 9);
    Ok(())
}

#[test]
fn shift_horizontal_selection_extends_and_shrinks_from_the_caret_in_both_directions()
-> Result<(), Box<dyn std::error::Error>> {
    let key = |key, shift| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers {
            shift,
            ..egui::Modifiers::NONE
        },
    };

    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::new(PlatformTextRasterConfig::default());
    let mut forward = surface("日本語⭐️");
    let _ = forward.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = forward.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 3, end: 9 },
    )));
    let _ = frame(&context, &mut adapter, &mut forward, Vec::new())?;
    let _ = frame(
        &context,
        &mut adapter,
        &mut forward,
        vec![key(egui::Key::ArrowRight, true)],
    )?;
    assert_eq!(
        (
            forward.state().text_area.selection.start,
            forward.state().text_area.selection.end
        ),
        (3, 15)
    );
    let _ = frame(
        &context,
        &mut adapter,
        &mut forward,
        vec![key(egui::Key::ArrowLeft, true)],
    )?;
    assert_eq!(
        (
            forward.state().text_area.selection.start,
            forward.state().text_area.selection.end
        ),
        (3, 9)
    );

    let mut reverse = surface("日本語⭐️");
    let _ = reverse.apply_action(TextSurfaceAction::SetFocus(true));
    let _ = reverse.apply_action(TextSurfaceAction::TextArea(TextAreaAction::Select(
        TextAreaSelection { start: 9, end: 3 },
    )));
    let _ = frame(&context, &mut adapter, &mut reverse, Vec::new())?;
    let _ = frame(
        &context,
        &mut adapter,
        &mut reverse,
        vec![key(egui::Key::ArrowLeft, true)],
    )?;
    assert_eq!(
        (
            reverse.state().text_area.selection.start,
            reverse.state().text_area.selection.end
        ),
        (9, 0)
    );
    let _ = frame(
        &context,
        &mut adapter,
        &mut reverse,
        vec![key(egui::Key::ArrowRight, true)],
    )?;
    assert_eq!(
        (
            reverse.state().text_area.selection.start,
            reverse.state().text_area.selection.end
        ),
        (9, 3)
    );
    Ok(())
}
