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

impl KucRootEventBatchDispatcher for SessionDispatcher {
    type Error = Infallible;

    fn dispatch_text_events(&mut self, _events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }
}

struct SessionForwarder;

impl KucRootEventBatchForwarder for SessionForwarder {
    type Error = String;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        transport
            .dispatch_once(&mut SessionDispatcher)
            .map(|_| ())
            .map_err(|error| format!("session event dispatch failed: {error:?}"))
    }
}

fn render_and_forward(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    lease: crate::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease,
    input: egui::RawInput,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    root.synchronize_with_lease(lease)
        .expect("current scenario lease synchronizes");
    render_current_and_forward(context, root, input)
}

fn render_current_and_forward(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    input: egui::RawInput,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    let mut output = None;
    let mut platform_output = context.run_ui(session_test_input(context, input), |ui| {
        output = Some(root.show_output_for_test(ui));
    });
    platform_output.textures_delta.clear();
    let output = output
        .expect("root renders")
        .expect("root output is available");
    output
        .events()
        .forward_once(&mut SessionForwarder)
        .expect("one-shot scenario event transport forwards");
    output
}

fn render_current(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    input: egui::RawInput,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    let mut output = None;
    crate::egui::run_ui_discard(context, session_test_input(context, input), |ui| {
        output = Some(root.show_output_for_test(ui));
    });
    output
        .expect("root renders")
        .expect("root output is available")
}
const SESSION_FOCUS_STAGE_COUNT: usize = 2;
fn focus_session(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    session: &FullTextCommandSurfaceScenarioSession,
    stages: &[crate::egui::text_command_surface::FullTextCommandSurfaceRawInputStage],
    lease_message: &str,
) {
    for stage in stages.iter().take(SESSION_FOCUS_STAGE_COUNT) {
        let mut input = egui::RawInput::default();
        stage.apply_to(&mut input);
        let _ = render_and_forward(
            context,
            root,
            session.synchronize_lease().expect(lease_message),
            input,
        );
    }
}

const SESSION_TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

fn session_test_input(context: &egui::Context, mut input: egui::RawInput) -> egui::RawInput {
    /* WHY: 初回の未指定画面だけを実寸fixtureにし、明示寸法と後続frameの保持は変えない。 */
    if context.cumulative_frame_nr() == 0 && input.screen_rect.is_none() {
        input.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            SESSION_TEST_VIEWPORT_SIZE,
        ));
    }
    input
}

fn selection_motion_input() -> egui::RawInput {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            SESSION_TEST_VIEWPORT_SIZE,
        )),
        ..egui::RawInput::default()
    };
    input.viewports.insert(
        egui::ViewportId::ROOT,
        egui::ViewportInfo {
            native_pixels_per_point: Some(1.0),
            ..egui::ViewportInfo::default()
        },
    );
    input
}

fn render_scenario_stage(
    context: &egui::Context,
    root: &mut crate::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    stage: &crate::egui::text_command_surface::FullTextCommandSurfaceRawInputStage,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    let mut input = egui::RawInput::default();
    stage.apply_to(&mut input);
    render_current_and_forward(context, root, input)
}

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
