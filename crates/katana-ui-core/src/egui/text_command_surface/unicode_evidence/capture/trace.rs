use super::super::constants::{
    IME_COMMIT_TEXT, IME_PREEDIT_TEXT, TRACE_POINTER_X, TRACE_POINTER_Y,
};
use super::super::{model::KucImeTraceEvidence, runner};
use super::KucUnicodeColorGlyphEvidenceError;
use crate::egui::text_command_surface::{EguiTextCommandSurfaceRoot, TextCommandSurfaceStyle};

pub(super) fn run_input_trace(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
    style: &TextCommandSurfaceStyle,
) -> Result<(runner::CapturedFrame, runner::CapturedFrame), KucUnicodeColorGlyphEvidenceError> {
    let _initial = runner::run_frame(context, root, style, Vec::new())?;
    let press = vec![runner::pointer_button(
        egui::pos2(TRACE_POINTER_X, TRACE_POINTER_Y),
        true,
    )];
    let _press = runner::run_frame(context, root, style, press)?;
    let release = vec![runner::pointer_button(
        egui::pos2(TRACE_POINTER_X, TRACE_POINTER_Y),
        false,
    )];
    let _release = runner::run_frame(context, root, style, release)?;
    let preedit_event = egui::Event::Ime(egui::ImeEvent::Preedit {
        text: IME_PREEDIT_TEXT.to_string(),
        active_range_chars: None,
    });
    let preedit = runner::run_frame(context, root, style, vec![preedit_event])?;
    let commit_event = egui::Event::Ime(egui::ImeEvent::Commit(IME_COMMIT_TEXT.to_string()));
    let committed = runner::run_frame(context, root, style, vec![commit_event])?;
    Ok((preedit, committed))
}

pub(super) fn ime_observation(
    preedit: &runner::CapturedFrame,
    committed: &runner::CapturedFrame,
) -> KucImeTraceEvidence {
    let preedit_event_seen = preedit.output.evidence_text.events.iter().any(|event| {
        matches!(
            event,
            crate::text_surface::TextSurfaceEvent::TextArea(
                crate::atom::TextAreaEvent::ImeComposition(value)
            ) if value.preedit == IME_PREEDIT_TEXT
        )
    });
    let commit_event_seen = committed.output.evidence_text.events.iter().any(|event| {
        matches!(
            event,
            crate::text_surface::TextSurfaceEvent::TextArea(
                crate::atom::TextAreaEvent::ImeCommit(value)
            ) if value == IME_COMMIT_TEXT
        )
    });
    KucImeTraceEvidence {
        preedit_scalars: IME_PREEDIT_TEXT.chars().map(u32::from).collect(),
        commit_scalars: IME_COMMIT_TEXT.chars().map(u32::from).collect(),
        preedit_event_seen,
        commit_event_seen,
    }
}
