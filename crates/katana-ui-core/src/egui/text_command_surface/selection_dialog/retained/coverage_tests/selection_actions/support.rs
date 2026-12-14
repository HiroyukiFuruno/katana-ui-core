use super::super::super::super::super::types::TextCommandSurfaceStyle;
use super::super::super::super::SelectionDialogOutput;
use super::super::super::SelectionDialogRetainedState;
use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

const SCREEN_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

pub(super) fn dialog_state(
    lease: super::super::super::super::model::SelectionDialogProjectionLease,
) -> (
    egui::Context,
    SelectionDialogRetainedState,
    TextCommandSurfaceStyle,
) {
    let context = egui::Context::default();
    context.enable_accesskit();
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    (
        context,
        SelectionDialogRetainedState::new(lease, &resources),
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
}

pub(super) fn frame(
    context: &egui::Context,
    state: &mut SelectionDialogRetainedState,
    style: &TextCommandSurfaceStyle,
    events: Vec<egui::Event>,
) -> (egui::FullOutput, SelectionDialogOutput) {
    let mut dialog = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN_SIZE)),
            events,
            ..egui::RawInput::default()
        },
        |ui| dialog = Some(state.show(ui.ctx(), style)),
    );
    output.textures_delta.clear();
    (
        output,
        dialog
            .expect("dialog frame ran")
            .expect("dialog rendering succeeds")
            .expect("dialog remains visible for this frame"),
    )
}

pub(super) fn accesskit_button(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("dialog control has an accessibility node")
}

pub(super) fn accesskit_click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    })
}

pub(super) fn key_press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
