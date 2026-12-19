#[path = "command_chrome_artifact_writer_composite.rs"]
mod command_chrome_artifact_writer_composite;

#[path = "command_chrome_artifact_writer_io.rs"]
mod command_chrome_artifact_writer_io;

use super::command_chrome_artifact::{CommandChromePlanPixels, render_command_chrome_plan};

use super::command_chrome_fixture::{FRAME_HEIGHT, FRAME_WIDTH};

use super::command_chrome_script::run_scripted_sequence;

use super::command_chrome_script_types::{
    CommandChromeArtifactError, CommandChromeArtifactFrame, CommandChromeArtifactSequence,
    StorybookCommandChromeManifest,
};

use command_chrome_artifact_writer_composite as composite;

use command_chrome_artifact_writer_io as io;

use katana_ui_core::render_model::UiRect;

use std::fs;

use std::path::Path;

pub(super) const ARTIFACT_GIF_FILE: &str = "command-chrome-motion.gif";

pub(super) const ARTIFACT_MANIFEST_FILE: &str = "command-chrome-manifest.json";

fn assert_command_chrome_paint_hashes(
    frame: &CommandChromeArtifactFrame,
) -> Result<(), CommandChromeArtifactError> {
    if frame.toolbar_pixels.paint_plan_hash != frame.toolbar.artifact.paint_plan_hash {
        return Err(CommandChromeArtifactError::Contract(format!(
            "toolbar paint plan hash mismatch on frame {}",
            frame.index
        )));
    }
    if frame.search_pixels.paint_plan_hash != frame.search.artifact.paint_plan_hash {
        return Err(CommandChromeArtifactError::Contract(format!(
            "search paint plan hash mismatch on frame {}",
            frame.index
        )));
    }
    if let (Some(pixels), Some(floating_artifact)) =
        (&frame.floating_pixels, frame.floating.as_ref())
    {
        let artifact = floating_artifact.artifact.as_ref().ok_or_else(|| {
            CommandChromeArtifactError::Contract(format!(
                "floating pixels exist but artifact missing on frame {}",
                frame.index
            ))
        })?;
        if pixels.paint_plan_hash != artifact.paint_plan_hash {
            return Err(CommandChromeArtifactError::Contract(format!(
                "floating paint plan hash mismatch on frame {}",
                frame.index
            )));
        }
    }
    Ok(())
}

fn assert_command_chrome_pixel_payload(
    frame: &CommandChromeArtifactFrame,
) -> Result<(), CommandChromeArtifactError> {
    if pixel_payload_is_invalid(&frame.toolbar_pixels) {
        return Err(CommandChromeArtifactError::Contract(format!(
            "toolbar pixels invalid on frame {}",
            frame.index
        )));
    }
    if pixel_payload_is_invalid(&frame.search_pixels) {
        return Err(CommandChromeArtifactError::Contract(format!(
            "search pixels invalid on frame {}",
            frame.index
        )));
    }
    Ok(())
}

fn pixel_payload_is_invalid(pixels: &CommandChromePlanPixels) -> bool {
    pixels.width == 0
        || pixels.height == 0
        || pixels.pixel_hash.is_empty()
        || pixels.rgba.is_empty()
}

#[cfg(test)]
#[path = "command_chrome_artifact_writer/tests.rs"]
mod tests;

#[path = "command_chrome_artifact_writer/artifact_chrome_command.rs"]
mod artifact_chrome_command;
pub(super) use artifact_chrome_command::write_scripted_artifact;

#[cfg(test)]
use artifact_chrome_command::{
    assert_command_chrome_sequence_contract, finish_artifact_sequence,
    run_command_chrome_artifact_sequence,
};
