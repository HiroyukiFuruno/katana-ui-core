use super::*;

use katana_ui_core::render_model::UiRect;

#[test]
fn assert_sequence_contract_verifies_expected_raw_input_traces()
-> Result<(), TextSurfaceArtifactError> {
    let sequence = run_scripted_sequence()?;
    assert_sequence_contract(&sequence)?;
    assert_copy_and_undo_raw_events(&sequence)?;
    assert_ime_and_context_raw_events(&sequence)?;
    assert_non_empty_step_pixels(&sequence);
    Ok(())
}

fn assert_copy_and_undo_raw_events(
    sequence: &TextSurfaceScriptResult,
) -> Result<(), TextSurfaceArtifactError> {
    let copy_step = step(sequence, "copy")?;
    assert!(
        copy_step
            .raw_events
            .iter()
            .any(|event| matches!(event, egui::Event::Copy))
    );
    assert!(copy_step.surface_focused);

    let undo_step = step(sequence, "history-undo")?;
    assert!(undo_step.raw_events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Key {
                key: egui::Key::Z,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            } if modifiers.command
        )
    }));

    Ok(())
}

fn assert_ime_and_context_raw_events(
    sequence: &TextSurfaceScriptResult,
) -> Result<(), TextSurfaceArtifactError> {
    let ime_preedit = step(sequence, "ime-preedit-star")?;
    assert!(ime_preedit.raw_events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Ime(egui::ImeEvent::Preedit { text: value, .. })
                if value == "⭐️"
        )
    }));

    let ime_commit = step(sequence, "ime-commit-star")?;
    assert!(ime_commit.raw_events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Ime(egui::ImeEvent::Commit(value))
                if value == "⭐️"
        )
    }));

    let context_target = step(sequence, "context-target")?;
    assert!(context_target.raw_events.iter().any(|event| matches!(
        event,
        egui::Event::PointerButton {
            button: egui::PointerButton::Secondary,
            ..
        }
    )));

    Ok(())
}

fn assert_non_empty_step_pixels(sequence: &TextSurfaceScriptResult) {
    assert!(
        sequence
            .steps
            .iter()
            .all(|step| !step.pixels.rgba.is_empty()),
        "each step must render non-empty paint plan raster"
    );
}

fn assert_missing_and_empty_sequences_are_rejected(base: &TextSurfaceScriptResult) {
    assert!(matches!(
        step(base, "missing"),
        Err(TextSurfaceArtifactError::Contract(error)) if error.contains("missing missing")
    ));

    let empty = TextSurfaceScriptResult { steps: Vec::new() };
    assert!(matches!(
        assert_sequence_contract(&empty),
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("produced no frames")
    ));
}

#[path = "tests/assert_contract_rejects.rs"]
mod assert_contract_rejects;
