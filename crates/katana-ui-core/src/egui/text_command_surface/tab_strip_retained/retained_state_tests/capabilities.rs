use super::*;

use crate::egui::text_command_surface::tab_strip_retained::{
    TabStripDragState, TabStripGroupDragState, TabStripRenameDraft,
};

use crate::egui::text_command_surface::{
    TabStripGroupCapabilities, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripProposal, TabStripProposalPort, TabStripProposalPortError, TabStripProposalPortHandle,
    TabStripTabCapabilities, TabStripTabTarget,
};

struct AcceptingPort;

struct RejectingPort;

#[test]
fn synchronize_lease_clears_consumed_rename_and_invalid_group_drag() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"stale-group");
    let initial = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(target.clone(), TabStripText::new("G"))
                .capabilities(TabStripGroupCapabilities::new().draggable(true)),
        );
    let mut state = build_state_with_projection(initial);
    state.inline_rename_consumed.push(target.copy_for_route());
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_owned(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("G", "Rename"))),
    };
    state.group_drag = Some(TabStripGroupDragState {
        source: target.copy_for_route(),
        label: TabStripText::new("G"),
        pointer: egui::Pos2::ZERO,
    });
    state.group_drag_release_pending = true;
    let next = TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"corr"));
    state
        .synchronize_lease(TabStripProjectionLease::new(next))
        .expect("stale group lease should synchronize");
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert!(state.inline_rename_consumed.is_empty());
    assert!(state.group_drag.is_none());
    assert!(!state.group_drag_release_pending);
}

#[test]
fn synchronize_lease_closes_rename_editor_when_rename_contract_is_revoked() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"rename-contract");
    let initial = || {
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).group(
            TabStripGroupDescriptor::new(target.clone(), TabStripText::new("G"))
                .capabilities(TabStripGroupCapabilities::new().renamable(true))
                .popup(
                    TabStripGroupPopupPresentation::new()
                        .rename_placeholder(TabStripText::new("Rename")),
                ),
        )
    };
    let mut state = build_state_with_projection(initial());
    state.inline_rename_consumed.push(target.copy_for_route());
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_owned(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("G", "Rename"))),
    };
    state
        .synchronize_lease(TabStripProjectionLease::new(
            TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"corr")).group(
                TabStripGroupDescriptor::new(target.clone(), TabStripText::new("G")),
            ),
        ))
        .expect("capability revocation should synchronize");
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert!(state.inline_rename_consumed.is_empty());

    let mut state = build_state_with_projection(initial());
    state.inline_rename_consumed.push(target.copy_for_route());
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".to_owned(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("G", "Rename"))),
    };
    state
        .synchronize_lease(TabStripProjectionLease::new(
            TabStripProjection::new(3, TabStripCorrelation::from_opaque_bytes(b"corr")).group(
                TabStripGroupDescriptor::new(target, TabStripText::new("G"))
                    .capabilities(TabStripGroupCapabilities::new().renamable(true))
                    .popup(TabStripGroupPopupPresentation::new()),
            ),
        ))
        .expect("placeholder revocation should synchronize");
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert!(state.inline_rename_consumed.is_empty());
}

#[path = "capabilities/drag_lease_synchronize.rs"]
mod drag_lease_synchronize;
