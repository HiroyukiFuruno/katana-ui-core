#[test]
fn physical_pointer_click_selects_tab_at_sanitized_root_boundary() -> Result<(), String> {
    let context = egui::Context::default();
    let mut process = SanitizedDocumentRootProcess::new(input_with_tab_projection(
        1,
        b"doc",
        "本文 ⭐️",
        tab_projection("次の文書"),
    ))?;
    let _ = render_record(&mut process, &context)?;
    let target = process
        .tab_frame
        .as_ref()
        .ok_or_else(|| "tab frame is not retained".to_owned())?
        .boundary_facts()
        .tab_rects
        .iter()
        .find(|(id, rect)| id == "sanitized-tab-0-1" && rect.width() > 0.0)
        .map(|(_, rect)| rect.center())
        .ok_or_else(|| "second tab widget rect is zero or absent".to_owned())?;

    for pressed in [true, false] {
        let _ = render_record_with_events(
            &mut process,
            &context,
            vec![egui::Event::PointerButton {
                pos: target,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            }],
        )?;
    }

    assert_eq!(
        process.tab_adapter.active_tab_id(),
        Some("sanitized-tab-0-1")
    );
    let frame = process
        .tab_frame
        .as_ref()
        .ok_or_else(|| "release frame is not retained".to_owned())?;
    let facts = frame.boundary_facts();
    assert!(facts.widget_rect.width() > 0.0);
    assert!(facts.events.iter().any(|event| matches!(
        event,
        CloseableTabStripEvent::TabSelected { tab_id }
            if tab_id.as_str() == "sanitized-tab-0-1"
    )));
    Ok(())
}

#[test]
fn zero_sized_real_root_frame_propagates_the_render_error() -> Result<(), String> {
    let mut process = SanitizedDocumentRootProcess::new(input(1, b"zero-canvas", "本文 ⭐️"))?;
    let context = egui::Context::default();
    let mut result = None;
    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::ZERO,
            )),
            ..egui::RawInput::default()
        },
        |ui| {
            result = Some(process.show(ui));
        },
    );

    assert!(result.expect("real root route executes").is_err());
    Ok(())
}

#[path = "rendering/record_changes_egui.rs"]
mod record_changes_egui;
use record_changes_egui::render_record_with_events;
