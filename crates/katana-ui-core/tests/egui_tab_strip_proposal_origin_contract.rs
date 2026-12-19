#![cfg(feature = "egui")]

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripContextMenuPresentation,
    TabStripControlPresentation, TabStripCorrelation, TabStripMenuEntry, TabStripMenuOperation,
    TabStripNavigationPresentation, TabStripProjection, TabStripProjectionLease, TabStripProposal,
    TabStripProposalOperation, TabStripProposalOrigin, TabStripProposalPort,
    TabStripProposalPortError, TabStripSurfaceCapabilities, TabStripTabCapabilities,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

type OriginRecord = (TabStripProposalOperation, Option<TabStripProposalOrigin>);

type OriginRecords = Arc<Mutex<Vec<OriginRecord>>>;

#[derive(Clone, Default)]
struct RecordingPort(OriginRecords);

#[path = "egui_tab_strip_proposal_origin_contract/recording_port.rs"]
mod recording_port;
use recording_port::token;

#[path = "egui_tab_strip_proposal_origin_contract/click.rs"]
mod click;
use click::{click, frame, projection};
