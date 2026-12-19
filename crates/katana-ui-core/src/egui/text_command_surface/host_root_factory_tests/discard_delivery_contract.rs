const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(320.0, 180.0);

use super::*;

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootEventTransport,
    KucGlobalAction, KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use crate::text_surface::TextSurfaceEvent;

const DOCUMENT_LABEL: &str = "Discard delivery document";

#[derive(Default)]
pub(super) struct RecordingForwarder {
    pub(super) text_events: Vec<TextSurfaceEvent>,
    pub(super) global_events: Vec<crate::egui::text_command_surface::KucGlobalActionEvent>,
    pub(super) batches: usize,
}

pub(super) fn run_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    discard_first_pass: bool,
) -> (egui::FullOutput, EguiTextCommandSurfaceHostRootFrame) {
    let mut passes = 0;
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_VIEWPORT_SIZE,
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            frame = Some(root.show(ui).expect("public root frame"));
            if discard_first_pass && passes == 0 {
                ui.ctx().request_discard("discard text surface input");
            }
            passes += 1;
        },
    );
    output.textures_delta.clear();
    if discard_first_pass {
        assert_eq!(passes, 2, "egui must render a confirmed retry pass");
    }
    (output, frame.expect("confirmed frame"))
}

pub(super) fn accesskit_bounds(output: &egui::FullOutput, label: &str) -> egui::Rect {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AccessKit update")
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == egui::accesskit::Role::MultilineTextInput
                && node.label() == Some(label))
            .then(|| node.bounds())
            .flatten()
        })
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("document bounds")
}

#[path = "discard_delivery_contract/root_forwarder_recording.rs"]
mod root_forwarder_recording;
pub(super) use root_forwarder_recording::{pointer_button, root};
