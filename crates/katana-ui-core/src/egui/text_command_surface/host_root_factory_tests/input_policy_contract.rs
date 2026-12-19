const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

use super::*;

use crate::atom::{TextAreaEvent, TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior};

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceSearchPresentation, SearchNavigationFocusScope,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchPresentation, CommandChromeText, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};

use crate::molecule::structured::{ReplaceMode, SearchOptions};

use crate::render_model::UiStateId;

use crate::text_surface::{
    TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfaceInputPolicyPresentation,
};

fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
    let mut frame = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_VIEWPORT_SIZE,
            )),
            events,
            ..RawInput::default()
        },
        |ui| frame = Some(root.show_output_for_test(ui)),
    );
    output.textures_delta.clear();
    frame
        .expect("root frame")
        .expect("root renders through public facade")
}

fn assert_newline_without_submit(events: &[TextSurfaceEvent]) {
    assert!(events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::KeyInput(key)) if key.key == crate::atom::TextAreaKey::Enter
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) if value == "\n"
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Submit(_)))),
        "document Enter policy must not produce a submit event"
    );
}

#[path = "input_policy_contract/enter_search_newline.rs"]
mod enter_search_newline;
