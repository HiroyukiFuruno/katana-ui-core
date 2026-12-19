use super::super::TabStripRootItem;

use super::*;

use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};

#[path = "retained_state_tests/capabilities.rs"]
mod capabilities;

#[path = "retained_state_tests/fixtures.rs"]
mod fixtures;

#[path = "retained_state_tests/lease_sync.rs"]
mod lease_sync;

#[path = "retained_state_tests/navigation.rs"]
mod navigation;

#[path = "retained_state_tests/scroll_offset.rs"]
mod scroll_offset;

use fixtures::*;

#[test]
fn show_renders_descriptor_fallback_when_root_order_is_empty() {
    let mut projection = build_projection_with_navigation();
    projection.root_items.clear();
    let mut state = build_state_with_projection(projection);
    let context = egui::Context::default();
    let mut output = None;
    let mut frame = context.run_ui(retained_input(Vec::new()), |ui| {
        output = Some(state.show(ui).expect("fallback descriptors should render"));
    });
    frame.textures_delta.clear();
    let output = output.expect("fallback show should produce output");
    assert!(output.paint_plan.operations.len() > 1);
    assert!(state.routes.proposal_for("root-tab-0-label").is_some());
    assert!(state.routes.proposal_for("root-group-0-header").is_none());
}

#[test]
fn show_skips_stale_root_item_indices_without_failing_the_frame() {
    let mut projection = build_projection_with_navigation();
    projection.root_items = vec![
        TabStripRootItem::Tab(usize::MAX),
        TabStripRootItem::Group(usize::MAX),
    ];
    let mut state = build_state_with_projection(projection);
    let context = egui::Context::default();
    let mut frame = context.run_ui(retained_input(Vec::new()), |ui| {
        state
            .show(ui)
            .expect("stale root item indices should be skipped");
    });
    frame.textures_delta.clear();
    assert!(state.projection.root_items.len() == 2);
}

#[test]
fn show_projection_keeps_empty_tab_and_group_labels_interactive() {
    let mut state = build_state_with_projection(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    ));
    let context = egui::Context::default();
    let valid = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"valid"));
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        state
            .show_projection(ui, &valid, &mut false, 0.0)
            .expect("valid projection should warm the retained renderer");
    });
    output.textures_delta.clear();

    for clear_root_items in [false, true] {
        let mut invalid_tab =
            TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"invalid-tab")).tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"empty-tab"),
                    TabStripText::new(""),
                ),
            );
        if clear_root_items {
            invalid_tab.root_items.clear();
        }
        assert_empty_projection_is_interactive(
            &context,
            &mut state,
            &invalid_tab,
            "empty tab frame should execute",
        );

        let mut invalid_group =
            TabStripProjection::new(3, TabStripCorrelation::from_opaque_bytes(b"invalid-group"))
                .group(TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"empty-group"),
                    TabStripText::new(""),
                ));
        if clear_root_items {
            invalid_group.root_items.clear();
        }
        assert_empty_projection_is_interactive(
            &context,
            &mut state,
            &invalid_group,
            "empty group frame should execute",
        );
    }
}

fn assert_empty_projection_is_interactive(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    projection: &TabStripProjection,
    message: &str,
) {
    let mut result = None;
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        result = Some(state.show_projection(ui, projection, &mut false, 0.0));
    });
    output.textures_delta.clear();
    assert!(result.expect(message).is_ok());
}

#[path = "retained_state_tests/drag_release.rs"]
mod drag_release;

#[path = "retained_state_tests/show_projection_raster.rs"]
mod show_projection_raster;
