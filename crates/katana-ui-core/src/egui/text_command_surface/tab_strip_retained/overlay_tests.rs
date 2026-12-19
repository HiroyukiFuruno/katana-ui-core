use super::super::tab_strip_proposal_port::{
    TabStripProposalOperationClass, TabStripProposalPort, TabStripProposalPortError,
};

use super::super::{OVERLAY_WIDTH_PX, TabStripPaintOperationKind, TabStripRenameDraft};

use super::*;

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
    TabStripGroupPopupPresentation, TabStripGroupTarget, TabStripMenuEntry, TabStripMenuOperation,
    TabStripProjection, TabStripProjectionLease, TabStripSwatchDescriptor, TabStripSwatchTarget,
    TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

use crate::molecule::RgbaColor;

use std::rc::Rc;

use std::sync::Arc;

const OVERLAY_TEST_VIEWPORT_WIDTH_PX: f32 = 320.0;

const OVERLAY_TEST_VIEWPORT_HEIGHT_PX: f32 = 180.0;

#[path = "overlay_tests/frames.rs"]
mod frames;

#[path = "overlay_tests/group_popup.rs"]
mod group_popup;

use frames::render_overlay_frame;

struct RecordingPort {
    operations: Rc<std::cell::RefCell<Vec<TabStripProposalOperationClass>>>,
}

#[test]
fn render_overlay_is_opened_for_group_popup_with_minimal_prefix() {
    let mut state = build_state();
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-popup"),
                TabStripText::new("group"),
            )
            .capabilities(TabStripGroupCapabilities::new().menu_available(true))
            .popup(
                TabStripGroupPopupPresentation::new().entry(TabStripMenuEntry::action(
                    TabStripText::new("open"),
                    TabStripText::new("open"),
                    TabStripMenuOperation::RequestClose,
                )),
            ),
        );
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_string(),
        anchor: egui::pos2(10.0, 10.0),
        submenu_path: Vec::new(),
        rename: None,
    };

    let context = egui::Context::default();
    let mut paint_plan = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        paint_plan = state
            .render_overlay(ui, &projection)
            .expect("overlay should render");
    });
    platform_output.textures_delta.clear();

    let plan = paint_plan.expect("overlay should produce a paint plan");
    assert!(plan.surface_bounds.width > 0 || plan.surface_bounds.height > 0);
}

#[test]
fn render_overlay_group_popup_cancel_keeps_no_rename_submission() {
    let mut state = build_state();
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"group-rename"),
                TabStripText::new("group"),
            )
            .capabilities(
                TabStripGroupCapabilities::new()
                    .menu_available(true)
                    .renamable(true),
            )
            .popup(
                TabStripGroupPopupPresentation::new()
                    .rename_placeholder(TabStripText::new("グループ名")),
            ),
        );
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_owned(),
        anchor: egui::pos2(10.0, 10.0),
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("group", "グループ名"))),
    };

    let context = egui::Context::default();
    let mut paint_plan = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..egui::RawInput::default()
        },
        |ui| {
            paint_plan = state
                .render_overlay(ui, &projection)
                .expect("rename popup should render");
        },
    );
    output.textures_delta.clear();

    assert!(paint_plan.is_none());
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
}

#[path = "overlay_tests/overlay_closed_fail.rs"]
mod overlay_closed_fail;
use overlay_closed_fail::{
    build_state, build_state_from_lease, first_overlay_row_center, overlay_input,
};
