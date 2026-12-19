use super::*;

#[test]
fn event_predicates_reject_unrelated_events() {
    let event = TextSurfaceEvent::FocusChanged(false);
    assert!(!is_focus_release_event(&event));
    assert!(!is_select_all_event(&event));
    assert!(!is_copy_event(&event));
    assert!(!is_undo_event(&event));
    assert!(!is_context_target_event(&event));
}

#[test]
fn assert_sequence_contract_rejects_reordered_steps() -> Result<(), TextSurfaceArtifactError> {
    let mut sequence = run_scripted_sequence()?;
    sequence.steps[0].name = "wrong-first";
    let error = assert_sequence_contract(&sequence);
    assert!(matches!(
        error,
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("the scripted actual-egui steps changed")
    ));
    assert_eq!("wrong-first", sequence.steps[0].name);
    Ok(())
}

#[test]
fn assert_sequence_contract_rejects_missing_focus_release_event()
-> Result<(), TextSurfaceArtifactError> {
    let mut sequence = run_scripted_sequence()?;
    assert_eq!(
        sequence
            .steps
            .iter()
            .filter(|step| step.name == "focus-release")
            .count(),
        1
    );
    sequence
        .steps
        .iter_mut()
        .filter(|step| step.name == "focus-release")
        .for_each(|step| step.events.clear());
    let result = assert_sequence_contract(&sequence);
    assert!(matches!(
        result,
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("focus-release did not produce its typed event")
    ));
    Ok(())
}

#[test]
fn assert_sequence_contract_rejects_missing_ime_preedit_evidence()
-> Result<(), TextSurfaceArtifactError> {
    let mut sequence = run_scripted_sequence()?;
    assert_eq!(
        sequence
            .steps
            .iter()
            .filter(|step| step.name == "ime-preedit-star")
            .count(),
        1
    );
    sequence
        .steps
        .iter_mut()
        .filter(|step| step.name == "ime-preedit-star")
        .for_each(|step| step.artifact.record.frame.preedit = None);
    let result = assert_sequence_contract(&sequence);
    assert!(matches!(
        result,
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("IME preedit did not retain the star variation selector")
    ));
    Ok(())
}

#[test]
fn assert_sequence_contract_rejects_unstable_viewport_bounds()
-> Result<(), TextSurfaceArtifactError> {
    let mut sequence = run_scripted_sequence()?;
    let first_surface_bounds = sequence.steps[0].artifact.record.frame.surface_bounds;
    sequence.steps[0].artifact.record.frame.surface_bounds = UiRect::new(
        first_surface_bounds.x + 1,
        first_surface_bounds.y,
        first_surface_bounds.width,
        first_surface_bounds.height,
    );
    let result = assert_sequence_contract(&sequence);
    assert!(matches!(
        result,
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("changed stable surface or viewport bounds")
    ));
    Ok(())
}

#[test]
fn assert_sequence_contract_rejects_each_remaining_invalid_frame_fact()
-> Result<(), TextSurfaceArtifactError> {
    let base = run_scripted_sequence()?;
    assert_missing_and_empty_sequences_are_rejected(&base);
    assert_invalid_pixels_and_scroll_are_rejected(&base);
    assert_invalid_ime_artifacts_are_rejected(base);
    Ok(())
}

pub(super) fn assert_invalid_pixels_and_scroll_are_rejected(base: &TextSurfaceScriptResult) {
    let mut invalid_pixels = base.clone();
    invalid_pixels.steps[0].pixels.rgba.clear();
    assert!(matches!(
        assert_sequence_contract(&invalid_pixels),
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("does not preserve the adapter paint plan pixels")
    ));

    let mut invalid_scroll = base.clone();
    invalid_scroll
        .steps
        .iter_mut()
        .filter(|step| step.name == "wheel-scroll")
        .for_each(|step| step.artifact.record.frame.viewport.scroll_y = 0);
    assert!(matches!(
        assert_sequence_contract(&invalid_scroll),
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("did not produce a scrolled actual-egui frame")
    ));
}

pub(super) fn assert_invalid_ime_artifacts_are_rejected(base: TextSurfaceScriptResult) {
    let mut invalid_caret = base.clone();
    invalid_caret
        .steps
        .iter_mut()
        .filter(|step| step.name == "ime-caret-release")
        .for_each(|step| {
            step.artifact.record.frame.selection_end =
                step.artifact.record.frame.selection_start.saturating_add(1);
        });
    assert!(matches!(
        assert_sequence_contract(&invalid_caret),
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("did not collapse the selection")
    ));

    let mut invalid_commit = base;
    invalid_commit
        .steps
        .iter_mut()
        .filter(|step| step.name == "ime-commit-star")
        .for_each(|step| step.artifact.record.raster_identity.clear());
    assert!(matches!(
        assert_sequence_contract(&invalid_commit),
        Err(TextSurfaceArtifactError::Contract(error))
            if error.contains("IME commit did not reach")
    ));
}
