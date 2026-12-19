use super::*;

#[test]
fn command_chrome_artifact_preserves_disabled_no_command_and_close_reasons()
-> Result<(), Box<dyn Error>> {
    let sequence = run_command_chrome_artifact_sequence()?;
    let manifest_frames = sequence
        .frames
        .iter()
        .map(|frame| frame.manifest_entry())
        .collect::<Vec<_>>();

    let disabled_frame = &manifest_frames[4];
    assert_eq!(disabled_frame.name, "frame-04");
    assert!(
        disabled_frame.typed_events.is_empty(),
        "disabled frame should not emit typed events"
    );

    assert!(
        manifest_frames
            .iter()
            .any(|frame| frame.toolbar_dropdown_close_reason.is_some()
                || frame.floating_close_reason.is_some())
    );
    assert!(
        manifest_frames
            .iter()
            .any(|frame| !frame.accessibility_labels.is_empty())
    );
    Ok(())
}

#[test]
fn command_chrome_artifact_plan_hashes_match_rendered_pixels() -> Result<(), Box<dyn Error>> {
    let sequence = run_command_chrome_artifact_sequence()?;

    for frame in &sequence.frames {
        assert_eq!(
            frame.toolbar_pixels.paint_plan_hash,
            frame.toolbar.artifact.paint_plan_hash
        );
        assert_eq!(
            frame.search_pixels.paint_plan_hash,
            frame.search.artifact.paint_plan_hash
        );
        if let Some(pixels) = &frame.floating_pixels {
            assert_eq!(
                Some(pixels.paint_plan_hash.as_str()),
                frame
                    .floating
                    .as_ref()
                    .and_then(|floating| floating.artifact.as_ref())
                    .map(|artifact| artifact.paint_plan_hash.as_str())
            );
        }
    }
    Ok(())
}

#[test]
fn command_chrome_artifact_sequence_tracks_raw_script_contract_hashes() -> Result<(), Box<dyn Error>>
{
    let script = run_scripted_sequence()?;
    let artifact_sequence = run_command_chrome_artifact_sequence()?;

    assert_eq!(script.frames.len(), artifact_sequence.frames.len());
    for (index, (script_frame, artifact_frame)) in script
        .frames
        .iter()
        .zip(&artifact_sequence.frames)
        .enumerate()
    {
        assert_script_and_artifact_frame_contract(index, script_frame, artifact_frame);
    }

    Ok(())
}

pub(super) fn assert_script_and_artifact_frame_contract(
    index: usize,
    script_frame: &CommandChromeScriptFrame,
    artifact_frame: &CommandChromeArtifactFrame,
) {
    let manifest = artifact_frame.manifest_entry();
    assert_eq!(index, artifact_frame.index);
    assert_eq!(artifact_frame.name, format!("frame-{index:02}"));
    assert_eq!(
        manifest.toolbar_frame_record_hash,
        script_frame.toolbar.artifact.frame_record_hash
    );
    assert_eq!(
        manifest.toolbar_paint_plan_hash,
        script_frame.toolbar.artifact.paint_plan_hash
    );
    assert_eq!(
        manifest.search_frame_record_hash,
        script_frame.search.artifact.frame_record_hash
    );
    assert_eq!(
        manifest.search_paint_plan_hash,
        script_frame.search.artifact.paint_plan_hash
    );
    assert_floating_frame_contract(
        index,
        script_frame,
        artifact_frame,
        manifest.floating_frame_record_hash.as_deref(),
        manifest.floating_paint_plan_hash.as_deref(),
    );
    let mut script_labels = script_frame.accesskit_labels.clone();
    script_labels.sort();
    script_labels.dedup();
    assert_eq!(script_labels, manifest.accessibility_labels);
    assert!(!manifest.toolbar_pixel_hash.is_empty());
    assert!(!manifest.search_pixel_hash.is_empty());
    assert!(!manifest.composite_pixel_hash.is_empty());
}

pub(super) fn assert_floating_frame_contract(
    index: usize,
    script_frame: &CommandChromeScriptFrame,
    artifact_frame: &CommandChromeArtifactFrame,
    manifest_record_hash: Option<&str>,
    manifest_paint_plan_hash: Option<&str>,
) {
    let has_floating_fidelity = script_frame.floating.record.is_some()
        || script_frame.floating.artifact.is_some()
        || !script_frame.floating.events.is_empty();
    assert_eq!(
        has_floating_fidelity,
        artifact_frame.floating.is_some(),
        "frame {index} floating artifact visibility mismatch"
    );
    if let (Some(script_artifact), Some(artifact_floating)) = (
        script_frame.floating.artifact.as_ref(),
        artifact_frame.floating.as_ref(),
    ) {
        assert_eq!(
            Some(script_artifact.frame_record_hash.as_str()),
            artifact_floating
                .artifact
                .as_ref()
                .map(|artifact| artifact.frame_record_hash.as_str())
        );
        assert_eq!(
            Some(script_artifact.frame_record_hash.as_str()),
            manifest_record_hash
        );
        assert_eq!(
            Some(script_artifact.paint_plan_hash.as_str()),
            manifest_paint_plan_hash
        );
    }
}
