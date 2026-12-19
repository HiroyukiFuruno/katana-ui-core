use super::super::tab_strip_proposal_port::TabStripProposalOperation;

use super::TabStripRouteTable;

use crate::egui::text_command_surface::TabStripControlPresentation;

use crate::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripSurfaceCapabilities,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

use crate::render_model::UiRect;

#[test]
fn response_id_resolves_only_the_current_frame_structural_route() {
    let projection =
        TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation")).tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"tab"),
                TabStripText::new("label"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
    let mut routes = TabStripRouteTable::from_projection(&projection);
    let response_id = egui::Id::unique("response");
    routes.register_response(
        "root-tab-0-label",
        response_id,
        UiRect::new(0, 0, 20, 20),
        "label",
        false,
    );

    assert!(matches!(
        routes.proposal_for_response(response_id),
        Some((_, TabStripProposalOperation::SelectTab(_)))
    ));
    routes.begin_frame();
    assert!(routes.proposal_for_response(response_id).is_none());
}

#[test]
fn disabled_response_route_cannot_produce_a_proposal() {
    let projection =
        TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation")).tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"tab"),
                TabStripText::new("label"),
            )
            .capabilities(TabStripTabCapabilities::new().selectable(true)),
        );
    let mut routes = TabStripRouteTable::from_projection(&projection);
    let response_id = egui::Id::unique("disabled-response");
    routes.register_response(
        "root-tab-0-label",
        response_id,
        UiRect::new(0, 0, 20, 20),
        "label",
        true,
    );

    assert!(routes.proposal_for_response(response_id).is_none());
}

#[path = "tests/group_nested_controls.rs"]
mod group_nested_controls;

#[path = "tests/routes_proposal_rename.rs"]
mod routes_proposal_rename;
