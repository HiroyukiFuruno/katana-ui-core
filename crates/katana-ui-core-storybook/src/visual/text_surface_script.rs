use super::text_surface_artifact::{RGBA_CHANNELS, render_artifact_frame};

use super::text_surface_fixture::{
    SURFACE_HEIGHT, SURFACE_WIDTH, paint_style, raster_style, text_surface_fixture,
};

use super::text_surface_script_steps::{EXPECTED_SCRIPT_NAMES, scripted_steps};

use super::text_surface_script_types::{
    ScriptedEguiFrame, TextSurfaceArtifactError, TextSurfaceArtifactStep, TextSurfaceScriptResult,
    has_colored_star_texture,
};

use katana_ui_core::egui::text_surface::{EguiTextSurfaceAdapter, EguiTextSurfaceError};

use katana_ui_core::render_model::UiRect;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceClipboardOperation, TextSurfaceEvent, TextSurfaceHistoryOperation,
};

fn verify_scrolled(sequence: &TextSurfaceScriptResult) -> Result<(), TextSurfaceArtifactError> {
    let wheel = step(sequence, "wheel-scroll")?;
    if wheel.artifact.record.frame.viewport.scroll_y <= 0
        || !wheel
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::Scrolled { .. }))
    {
        return Err(TextSurfaceArtifactError::Contract(
            "wheel input did not produce a scrolled actual-egui frame".to_string(),
        ));
    }
    let ime_caret = step(sequence, "ime-caret-release")?;
    if ime_caret.artifact.record.frame.selection_start
        != ime_caret.artifact.record.frame.selection_end
    {
        return Err(TextSurfaceArtifactError::Contract(
            "the actual pointer did not collapse the selection before IME".to_string(),
        ));
    }
    Ok(())
}

fn verify_ime(sequence: &TextSurfaceScriptResult) -> Result<(), TextSurfaceArtifactError> {
    let preedit = step(sequence, "ime-preedit-star")?;
    if preedit
        .artifact
        .record
        .frame
        .preedit
        .as_ref()
        .map(|value| value.text.as_str())
        != Some("⭐️")
    {
        return Err(TextSurfaceArtifactError::Contract(
            "IME preedit did not retain the star variation selector".to_string(),
        ));
    }
    let committed = step(sequence, "ime-commit-star")?;
    if !committed.artifact.record.raster_identity.contains("二行目")
        || !committed.artifact.record.raster_identity.contains("⭐️")
        || !has_colored_star_texture(&committed.artifact)
    {
        return Err(TextSurfaceArtifactError::Contract(
            "IME commit did not reach the platform-raster paint plan".to_string(),
        ));
    }
    Ok(())
}

fn require_event(
    sequence: &TextSurfaceScriptResult,
    name: &str,
    predicate: impl Fn(&TextSurfaceEvent) -> bool,
) -> Result<(), TextSurfaceArtifactError> {
    let artifact_step = step(sequence, name)?;
    if artifact_step.events.iter().any(predicate) {
        Ok(())
    } else {
        Err(TextSurfaceArtifactError::Contract(format!(
            "{name} did not produce its typed event: focused={} raw={:?} typed={:?}",
            artifact_step.surface_focused, artifact_step.raw_events, artifact_step.events
        )))
    }
}

#[cfg(test)]
#[path = "text_surface_script/tests.rs"]
mod tests;

#[path = "text_surface_script/event_run_scripted.rs"]
mod event_run_scripted;
use event_run_scripted::step;
pub(super) use event_run_scripted::{assert_sequence_contract, run_scripted_sequence};

#[cfg(test)]
use event_run_scripted::{
    is_context_target_event, is_copy_event, is_focus_release_event, is_select_all_event,
    is_undo_event,
};
