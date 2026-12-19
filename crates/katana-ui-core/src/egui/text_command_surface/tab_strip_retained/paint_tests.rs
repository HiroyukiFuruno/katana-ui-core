use super::super::{ICON_SIZE_PX, TabStripIcon};

use super::super::{TabStripIconControl, TabStripPaintOperationKind};

use super::*;

use crate::egui::text_command_surface::tab_strip_proposal_port::{
    TabStripProposalPort, TabStripProposalPortError,
};

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupTarget,
    TabStripProjection, TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

use crate::svg_raster::{UiSvgRasterConfig, UiSvgRasterizer};

use std::sync::Arc;

const PAINT_TEST_VIEWPORT_HEIGHT_PX: f32 = 40.0;

const ICON_TEST_BOUNDS_WIDTH_PX: f32 = 180.0;

#[path = "paint_tests/drag.rs"]
mod drag;

#[path = "paint_tests/group_interaction.rs"]
mod group_interaction;

#[path = "paint_tests/raster_failures.rs"]
mod raster_failures;

#[path = "paint_tests/rename.rs"]
mod rename;

#[path = "paint_tests/render_support.rs"]
mod render_support;

use render_support::{
    expanded_group, render_icon_control_pair, render_tab_frame, trailing_control_tab,
};

#[test]
fn render_tab_renders_trailing_control_when_present() {
    let mut state = build_state();
    let mut operations = Vec::new();
    let mut active_reveal_pending = false;
    let mut x = 0.0;
    let tab = trailing_control_tab(true);

    let context = egui::Context::default();
    render_tab_frame(
        &context,
        &mut state,
        &tab,
        "root-tab-0",
        &mut x,
        &mut operations,
        &mut active_reveal_pending,
    );

    assert!(tab.capabilities.closeable);
    assert!(x > 0.0);
    assert!(
        operations
            .iter()
            .any(|operation| matches!(operation.kind, TabStripPaintOperationKind::Texture { .. }))
    );

    let tab_without_trailing = trailing_control_tab(false);
    let mut x_without_trailing = 0.0;
    let mut operations_without_trailing = Vec::new();
    let mut active_reveal_pending = false;
    render_tab_frame(
        &context,
        &mut state,
        &tab_without_trailing,
        "root-tab-1",
        &mut x_without_trailing,
        &mut operations_without_trailing,
        &mut active_reveal_pending,
    );

    assert!(x > x_without_trailing);
}

struct NullPort;

impl TabStripProposalPort for NullPort {
    fn forward_proposal(
        &mut self,
        _proposal: crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Ok(())
    }
}

#[path = "paint_tests/render_build_state.rs"]
mod render_build_state;
use render_build_state::{build_state, build_state_from_lease};
