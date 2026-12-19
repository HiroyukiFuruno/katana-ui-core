#![cfg(feature = "egui")]

use std::sync::{Arc, Mutex};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, TabStripContextMenuPresentation, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupPopupPresentation,
    TabStripGroupTarget, TabStripMenuEntry, TabStripMenuOperation, TabStripProjection,
    TabStripProjectionLease, TabStripProposal, TabStripProposalBatch, TabStripProposalOperation,
    TabStripProposalPort, TabStripProposalPortError, TabStripRenamePolicy,
    TabStripSwatchDescriptor, TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText, TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

type RenameDelivery = (TabStripGroupTarget, TabStripCorrelation, String);

type RenameDeliveries = Arc<Mutex<Vec<RenameDelivery>>>;

#[derive(Default)]
struct RecordingPort {
    starts: Arc<Mutex<Vec<(TabStripGroupTarget, TabStripCorrelation)>>>,
    names: Arc<Mutex<Vec<String>>>,
}

#[derive(Clone)]
struct BatchPriorityPort {
    batches: Arc<Mutex<Vec<Vec<&'static str>>>>,
    individual_names: Arc<Mutex<Vec<String>>>,
}

#[path = "egui_tab_strip_group_rename_full_root_contract/committed_name_projects_into.rs"]
mod committed_name_projects_into;

#[path = "egui_tab_strip_group_rename_full_root_contract/projection_menu_tab.rs"]
mod projection_menu_tab;
use projection_menu_tab::{
    group_then_tab_menu_projection, labeled_projection, tab_menu_projection,
};

#[path = "egui_tab_strip_group_rename_full_root_contract/same_frame_inline_request.rs"]
mod same_frame_inline_request;

#[path = "egui_tab_strip_group_rename_full_root_contract/open_tab_context_menu.rs"]
mod open_tab_context_menu;

#[path = "egui_tab_strip_group_rename_full_root_contract/swatch.rs"]
mod swatch;
use swatch::access_bounds;

#[path = "egui_tab_strip_group_rename_full_root_contract/same_group_reprojection_reopens.rs"]
mod same_group_reprojection_reopens;

#[path = "egui_tab_strip_group_rename_full_root_contract/frame_discard_same.rs"]
mod frame_discard_same;
use frame_discard_same::{frame, frame_discard, frame_discard_with_events};

#[path = "egui_tab_strip_group_rename_full_root_contract/does_not_start.rs"]
mod does_not_start;

#[path = "egui_tab_strip_group_rename_full_root_contract/projection.rs"]
mod projection;
use projection::{projection, projection_variant, replacement_projection, token};

#[path = "egui_tab_strip_group_rename_full_root_contract/public_full_root_reprojects.rs"]
mod public_full_root_reprojects;

#[path = "egui_tab_strip_group_rename_full_root_contract/after_same_start.rs"]
mod after_same_start;

#[path = "egui_tab_strip_group_rename_full_root_contract/discarded_input_does_not.rs"]
mod discarded_input_does_not;

#[path = "egui_tab_strip_group_rename_full_root_contract/public_full_root_rename.rs"]
mod public_full_root_rename;
