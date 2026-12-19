#![cfg(feature = "egui")]

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupPlacement,
    TabStripGroupTarget, TabStripProjection, TabStripProjectionLease, TabStripProposal,
    TabStripProposalOperation, TabStripProposalPort, TabStripProposalPortError, TabStripText,
    TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Clone)]
struct RecordingPort {
    operations: Arc<Mutex<Vec<TabStripProposalOperation>>>,
    group_order: Arc<Mutex<Vec<TabStripGroupTarget>>>,
}

fn input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1280.0, 720.0),
        )),
        events,
        ..Default::default()
    }
}

fn bounds(full: &egui::FullOutput, label: &str) -> egui::Rect {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == Role::Button && node.label() == Some(label))
                    .then(|| node.bounds())
                    .flatten()
                    .map(|rect| {
                        egui::Rect::from_min_max(
                            egui::pos2(rect.x0 as f32, rect.y0 as f32),
                            egui::pos2(rect.x1 as f32, rect.y1 as f32),
                        )
                    })
            })
        })
        .expect(label)
}

#[path = "egui_tab_strip_group_drag_contract/recording_port.rs"]
mod recording_port;
use recording_port::frame;

#[path = "egui_tab_strip_group_drag_contract/group.rs"]
mod group;
use group::{projection, token};
