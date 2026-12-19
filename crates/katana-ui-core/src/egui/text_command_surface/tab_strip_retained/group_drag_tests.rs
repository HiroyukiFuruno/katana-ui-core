use super::super::tab_strip_proposal_port::{
    TabStripProposal, TabStripProposalPort, TabStripProposalPortError, TabStripProposalPortHandle,
};

use super::*;

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor,
    TabStripGroupPlacement, TabStripProjection, TabStripProjectionLease, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig};

use std::cell::RefCell;

use std::sync::Arc;

struct RecordingPort {
    proposals: std::rc::Rc<RefCell<usize>>,
}

#[test]
fn ongoing_group_drag_skips_self_and_tab_candidates_and_keeps_feedback() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source");
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let tab = TabStripTabTarget::from_opaque_bytes(b"tab");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(source.copy_for_route(), TabStripText::new("Source"))
                .capabilities(TabStripGroupCapabilities::new().draggable(true)),
        )
        .group(TabStripGroupDescriptor::new(
            target.copy_for_route(),
            TabStripText::new("Target"),
        ))
        .tab(TabStripTabDescriptor::new(
            tab.copy_for_route(),
            TabStripText::new("Tab"),
        ));
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("retained state");
    let candidate_bounds = egui::Rect::from_min_size(egui::pos2(20.0, 0.0), egui::vec2(40.0, 20.0));
    state.group_drag_candidates = group_drag_candidates(
        source.copy_for_route(),
        tab,
        target.copy_for_route(),
        candidate_bounds,
    );
    let pointer = egui::pos2(58.0, 10.0);
    let strip = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 20.0));
    state.group_drag = Some(super::super::TabStripGroupDragState {
        source: source.copy_for_route(),
        label: TabStripText::new("Source"),
        pointer,
    });
    let operations = resolve_ongoing_group_drag(&mut state, strip);
    assert!(!operations.is_empty());
    assert_eq!(
        state.group_drag.as_ref().map(|drag| &drag.source),
        Some(&source)
    );
    let drop = state
        .resolve_group_drop(pointer, &source, strip)
        .expect("destination");
    assert!(matches!(drop.destination, TabStripGroupPlacement::After(value) if value == target));
}

fn resolve_ongoing_group_drag(
    state: &mut TabStripRetainedState,
    strip: egui::Rect,
) -> Vec<crate::egui::text_command_surface::tab_strip_retained::TabStripPaintOperation> {
    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .resolve_group_drag(ui, strip, &mut operations)
            .expect("ongoing drag");
    });
    output.textures_delta.clear();
    operations
}

fn group_drag_candidates(
    source: TabStripGroupTarget,
    tab: TabStripTabTarget,
    target: TabStripGroupTarget,
    bounds: egui::Rect,
) -> Vec<super::super::TabStripDropCandidate> {
    [
        TabStripDropCandidateKind::Group(source),
        TabStripDropCandidateKind::Tab(tab),
        TabStripDropCandidateKind::Group(target),
    ]
    .into_iter()
    .map(|kind| super::super::TabStripDropCandidate { bounds, kind })
    .collect()
}

#[test]
fn middle_of_non_source_group_candidate_has_no_drop_destination() {
    let source = TabStripGroupTarget::from_opaque_bytes(b"source");
    let target = TabStripGroupTarget::from_opaque_bytes(b"target");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(TabStripGroupDescriptor::new(
            source.copy_for_route(),
            TabStripText::new("Source"),
        ))
        .group(TabStripGroupDescriptor::new(
            target.copy_for_route(),
            TabStripText::new("Target"),
        ));
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("retained state");
    state.group_drag_candidates = vec![super::super::TabStripDropCandidate {
        bounds: egui::Rect::from_min_max(egui::pos2(20.0, 0.0), egui::pos2(60.0, 20.0)),
        kind: TabStripDropCandidateKind::Group(target.copy_for_route()),
    }];
    let strip = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(120.0, 20.0));
    assert!(
        state
            .resolve_group_drop(egui::pos2(40.0, 10.0), &source, strip)
            .is_none()
    );
}

#[path = "group_drag_tests/end_of_strip.rs"]
mod end_of_strip;

#[path = "group_drag_tests/drag_group_port.rs"]
mod drag_group_port;
