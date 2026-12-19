#![cfg(feature = "egui")]

use std::sync::{Arc, Mutex};

use egui::epaint::Shape;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripCorrelation, TabStripDropPolicy,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripProjection,
    TabStripProjectionLease, TabStripProposal, TabStripProposalOperation, TabStripProposalPort,
    TabStripProposalPortError, TabStripSurfaceCapabilities, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabPlacement, TabStripTabTarget, TabStripText,
    TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const GHOST_RGBA: [u8; 4] = [62, 83, 101, 230];

const INDICATOR_RGBA: [u8; 4] = [121, 192, 255, 255];

#[derive(Clone, Default)]
struct RecordingPort(Arc<Mutex<Vec<TabStripProposalOperation>>>);

enum DropLocation {
    Start,
    LeftOfBoundary,
    RightOfBoundary,
    Tie,
    End,
}

#[path = "egui_tab_strip_nearest_drop_full_root_contract/capability_end_nearest.rs"]
mod capability_end_nearest;

#[path = "egui_tab_strip_nearest_drop_full_root_contract/nearest_visible.rs"]
mod nearest_visible;

#[path = "egui_tab_strip_nearest_drop_full_root_contract/collapsed_frame.rs"]
mod collapsed_frame;
use collapsed_frame::{collapsed_only_projection, frame, overflow_frame};

#[path = "egui_tab_strip_nearest_drop_full_root_contract/ghost_nearest_uses.rs"]
mod ghost_nearest_uses;

#[path = "egui_tab_strip_nearest_drop_full_root_contract/recording_port.rs"]
mod recording_port;
use recording_port::{has_fill, projection, run_drag, token};

#[path = "egui_tab_strip_nearest_drop_full_root_contract/projection.rs"]
mod projection;
use projection::{bounds, filled_rect, overflow_projection};

#[path = "egui_tab_strip_nearest_drop_full_root_contract/nearest_scrolled_viewport_uses.rs"]
mod nearest_scrolled_viewport_uses;
