#[path = "text_command_root_storybook_sequence/evidence.rs"]
mod evidence;
#[path = "text_command_root_storybook_sequence/input.rs"]
mod input;
#[path = "text_command_root_storybook_sequence/scenario.rs"]
mod scenario;

use super::model::{FullRootArtifactError, FullRootSequence};
use super::{FULL_ROOT_FRAME_COUNT, build_root, validate_full_root_frame_count};
use eframe::egui;
#[cfg(test)]
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::Path;

pub(super) fn run_scripted_sequence() -> Result<FullRootSequence, FullRootArtifactError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = build_root()?;
    let steps = scenario::scripted_steps()
        .into_iter()
        .map(|step| evidence::capture_step(&context, &mut root, step))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(FullRootSequence { steps })
}

pub(super) fn validate_sequence(sequence: &FullRootSequence) -> Result<(), FullRootArtifactError> {
    validate_full_root_frame_count(sequence)?;
    if sequence.steps.len() != FULL_ROOT_FRAME_COUNT {
        return Err(FullRootArtifactError::Contract(format!(
            "full-root trace must contain exactly {FULL_ROOT_FRAME_COUNT} steps"
        )));
    }
    let identity = sequence
        .steps
        .first()
        .ok_or(FullRootArtifactError::Contract(
            "full-root trace is empty".into(),
        ))?
        .evidence
        .identity
        .as_str();
    if identity.is_empty() {
        return Err(FullRootArtifactError::Contract(format!(
            "unexpected root identity: {identity}"
        )));
    }
    if sequence
        .steps
        .iter()
        .any(|step| step.evidence.event_receipt.root_identity != step.evidence.identity)
    {
        return Err(FullRootArtifactError::Contract(
            "root event receipt identity does not match the retained root record".into(),
        ));
    }
    if sequence
        .steps
        .iter()
        .any(|step| step.evidence.event_receipt.forwarder_calls != 1)
    {
        return Err(FullRootArtifactError::Contract(
            "a root event batch was not forwarded exactly once".into(),
        ));
    }
    validate_required_steps(sequence)
}

fn validate_required_steps(sequence: &FullRootSequence) -> Result<(), FullRootArtifactError> {
    for required in scenario::required_step_names() {
        let step = sequence
            .steps
            .iter()
            .find(|step| step.name == *required)
            .ok_or_else(|| FullRootArtifactError::Contract(format!("missing step {required}")))?;
        if step.evidence.event_receipt.event_cardinality == 0 {
            return Err(FullRootArtifactError::Contract(format!(
                "step {required} produced no typed root event"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn frame_sequence_sha256(
    frame_paths: &[impl AsRef<Path>],
) -> Result<String, FullRootArtifactError> {
    let mut digest = Sha256::new();
    digest.update((frame_paths.len() as u64).to_le_bytes());
    for path in frame_paths {
        let bytes = fs::read(path.as_ref())?;
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
    }
    Ok(hex::encode(digest.finalize()))
}

#[cfg(test)]
#[path = "text_command_root_storybook_sequence/tests.rs"]
mod tests;
