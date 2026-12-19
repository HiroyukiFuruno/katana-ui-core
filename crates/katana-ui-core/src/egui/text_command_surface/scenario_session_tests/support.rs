use super::{
    FullTextCommandSurfaceScenarioError, FullTextCommandSurfaceScenarioSession,
    ScenarioSessionState, ScenarioSessionUpdate, valid_selection,
};

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
    FullTextCommandSurfaceScenarioId, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
    TextCommandSurfaceStyle,
};

use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchEvent, CommandChromeToolbarEvent,
    FloatingCommandToolbarEvent,
};

use crate::molecule::selection::ContextMenuEvent;

use crate::molecule::structured::ReplaceMode;

use crate::text_surface::TextSurfaceEvent;

use std::convert::Infallible;

struct SessionDispatcher;

struct SessionForwarder;

const SESSION_FOCUS_STAGE_COUNT: usize = 2;

const SESSION_TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

fn assert_text_and_ime_stage(
    opening: &crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) {
    assert!(opening.evidence_text.events.iter().any(|event| {
        matches!(
            event,
            crate::text_surface::TextSurfaceEvent::TextArea(
                crate::atom::TextAreaEvent::Change(value)
            ) if value.contains("consumer artifact input")
        )
    }));

    let ime = opening;
    assert!(ime.evidence_text.events.iter().any(|event| {
        matches!(
            event,
            crate::text_surface::TextSurfaceEvent::TextArea(
                crate::atom::TextAreaEvent::ImeCommit(value)
            ) if value == "入力"
        )
    }));
    assert!(
        ime.evidence_text
            .record
            .frame
            .layout_identity
            .contains("入力"),
        "the focused TextAreaState retains the IME commit"
    );
}

#[path = "support/session_render_forward.rs"]
mod session_render_forward;
use session_render_forward::{
    focus_session, render_and_forward, render_current, render_current_and_forward,
    render_scenario_stage, selection_motion_input,
};
