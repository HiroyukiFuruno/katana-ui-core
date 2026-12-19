use super::*;

pub(super) fn build_state_from_lease(lease: TabStripProjectionLease) -> TabStripRetainedState {
    let config = crate::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    TabStripRetainedState::from_lease(lease, catalog, config)
        .expect("tab strip retained state should be constructible")
}

pub(super) fn build_state() -> TabStripRetainedState {
    build_state_from_lease(TabStripProjectionLease::new(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"corr"),
    )))
}

#[test]
fn render_group_renders_nested_children_when_not_collapsed() {
    let mut state = build_state();
    let group = expanded_group();

    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut next_x = 0.0;
    let mut active_reveal_pending = false;
    let mut candidate_count = 0;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        let bounds = ui.available_rect_before_wrap();
        state
            .render_group(
                ui,
                &group,
                "root-group-0".to_string(),
                &mut next_x,
                bounds,
                &mut operations,
                &mut active_reveal_pending,
            )
            .expect("expanded group should render nested items");
        candidate_count = state.drag_candidates.len();
    });
    platform_output.textures_delta.clear();

    assert!(operations.len() > 1);
    assert!(next_x > 0.0);
    assert!(
        candidate_count >= 2,
        "expanded group should collect child candidates"
    );
}

#[test]
fn render_group_skips_nested_children_when_collapsed() {
    let mut state = build_state();
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group-parent-collapsed"),
        TabStripText::new("parent"),
    )
    .capabilities(
        TabStripGroupCapabilities::new()
            .collapsed(true)
            .accepts_tab_drop(true)
            .collapsible(false),
    )
    .tab(TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"tab-child-collapsed"),
        TabStripText::new("child"),
    ));

    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut next_x = 0.0;
    let mut active_reveal_pending = false;
    let mut candidates = 0;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        let bounds = ui.available_rect_before_wrap();
        state
            .render_group(
                ui,
                &group,
                "root-group-0".to_string(),
                &mut next_x,
                bounds,
                &mut operations,
                &mut active_reveal_pending,
            )
            .expect("collapsed group should still render header");
        candidates = state.drag_candidates.len();
    });
    platform_output.textures_delta.clear();

    assert!(!operations.is_empty());
    assert_eq!(
        candidates, 1,
        "collapsed group should not recurse into child descriptors"
    );
}

#[test]
fn render_icon_control_records_disabled_and_enabled_background_branches() {
    let mut state = build_state();
    let context = egui::Context::default();
    let mut operations = Vec::new();
    let mut x = 0.0;
    let bounds = egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(ICON_TEST_BOUNDS_WIDTH_PX, PAINT_TEST_VIEWPORT_HEIGHT_PX),
    );

    render_icon_control_pair(&context, &mut state, bounds, &mut x, &mut operations);

    assert!(
        operations
            .iter()
            .any(|operation| matches!(operation.kind, TabStripPaintOperationKind::Fill { .. }))
    );
    assert!(
        operations
            .iter()
            .any(|operation| matches!(operation.kind, TabStripPaintOperationKind::Texture { .. }))
    );
    assert!(x > 0.0);
}
