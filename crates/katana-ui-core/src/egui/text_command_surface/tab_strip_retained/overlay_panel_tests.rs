use super::super::support::{TabStripOverlayOutcome, TabStripOverlayPanel};

use super::super::{OVERLAY_BACKGROUND_RGBA, OVERLAY_WIDTH_PX, TabStripPaintOperationKind};

use super::*;

use crate::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripMenuEntry, TabStripMenuOperation,
    TabStripProjection, TabStripProjectionLease, TabStripProposalPort, TabStripProposalPortError,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

use std::sync::Arc;

const OVERLAY_TEST_VIEWPORT_WIDTH_PX: f32 = 480.0;

const OVERLAY_TEST_VIEWPORT_HEIGHT_PX: f32 = 240.0;

const SUBMENU_TEST_VIEWPORT_WIDTH_PX: f32 = 200.0;

const SUBMENU_TEST_VIEWPORT_HEIGHT_PX: f32 = 120.0;

const OVERLAY_TEST_ANCHOR: egui::Pos2 = egui::pos2(10.0, 10.0);

#[path = "overlay_panel_tests/failures.rs"]
mod failures;

#[path = "overlay_panel_tests/rows_and_submenus.rs"]
mod rows_and_submenus;

#[path = "overlay_panel_tests/tree_frames.rs"]
mod tree_frames;

struct NullPort;

#[path = "overlay_panel_tests/frame_render_tree.rs"]
mod frame_render_tree;
use frame_render_tree::{first_row_center, render_panel_frame, render_tree_frame};

#[path = "overlay_panel_tests/overlay_build_state.rs"]
mod overlay_build_state;
use overlay_build_state::{build_state, build_state_from_lease, overlay_input};
