use super::super::command_chrome_script::CommandChromeScriptFrame;

use super::super::command_chrome_script::run_scripted_sequence;

use super::super::command_chrome_script_types::{
    CommandChromeArtifactFrame, CommandChromeArtifactSequence,
};

use super::{
    ARTIFACT_GIF_FILE, ARTIFACT_MANIFEST_FILE, assert_command_chrome_sequence_contract,
    finish_artifact_sequence, run_command_chrome_artifact_sequence, write_scripted_artifact,
};

use serde::Deserialize;

use sha2::{Digest, Sha256};

use std::error::Error;

use std::fs;

use std::io::Write;

use std::path::{Path, PathBuf};

const EXPECTED_FRAME_COUNT: usize = 34;

#[derive(Deserialize)]
struct TestManifest {
    frames: Vec<TestManifestFrame>,
}

#[derive(Deserialize)]
struct TestManifestFrame {
    png: String,
    frame_bounds: katana_ui_core::render_model::UiRect,
}

#[test]
fn command_chrome_artifact_records_language_and_star_variation_facts() -> Result<(), Box<dyn Error>>
{
    let sequence = run_command_chrome_artifact_sequence()?;
    let manifest_frames = sequence
        .frames
        .iter()
        .map(|frame| frame.manifest_entry())
        .collect::<Vec<_>>();

    assert!(
        manifest_frames
            .iter()
            .any(|frame| frame.star_variation_selector_present),
        "should record variation-selector based star rendering",
    );
    assert!(
        manifest_frames
            .iter()
            .any(|frame| frame.color_emoji_texture_present),
        "should record colored star texture",
    );
    assert!(
        manifest_frames
            .iter()
            .any(|frame| !frame.palette_identities.is_empty()),
        "should record texture identities",
    );
    Ok(())
}

fn assert_corrupted_floating_evidence_is_rejected(sequence: &CommandChromeArtifactSequence) {
    let floating_indices = sequence
        .frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            (frame.floating_pixels.is_some()
                && frame
                    .floating
                    .as_ref()
                    .and_then(|floating| floating.artifact.as_ref())
                    .is_some())
            .then_some(index)
        })
        .collect::<Vec<_>>();
    assert!(!floating_indices.is_empty());
    for index in floating_indices {
        let mut missing_artifact = sequence.clone();
        missing_artifact.frames[index]
            .floating
            .iter_mut()
            .for_each(|floating| floating.artifact = None);
        assert!(assert_command_chrome_sequence_contract(&missing_artifact).is_err());
        let mut mismatched_pixels = sequence.clone();
        mismatched_pixels.frames[index]
            .floating_pixels
            .iter_mut()
            .for_each(|pixels| pixels.paint_plan_hash = "mismatch".to_owned());
        assert!(assert_command_chrome_sequence_contract(&mismatched_pixels).is_err());
    }
}

fn assert_corrupted_payloads_are_rejected(sequence: CommandChromeArtifactSequence) {
    let mut corrupted = sequence.clone();
    corrupted.frames[0].toolbar_pixels.width = 0;
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].search_pixels.height = 0;
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].toolbar_pixels.rgba.clear();
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].search_pixels.rgba.clear();
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].search.record.bounds.width = 0;
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].composite_pixels.pixel_hash.clear();
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence.clone();
    corrupted.frames[0].composite_pixels.rgba.fill(0);
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
    let mut corrupted = sequence;
    corrupted.frames[0].composite_pixels.rgba = vec![1];
    assert!(assert_command_chrome_sequence_contract(&corrupted).is_err());
}

#[path = "tests/chrome_command_artifact.rs"]
mod chrome_command_artifact;

#[path = "tests/artifact_chrome_command.rs"]
mod artifact_chrome_command;
