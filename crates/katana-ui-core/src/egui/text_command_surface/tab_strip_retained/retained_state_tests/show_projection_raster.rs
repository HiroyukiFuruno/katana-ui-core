use super::*;

#[test]
fn show_updates_projection_and_clears_active_reveal_when_rendered() {
    let projection = build_projection_with_reveal();
    let mut state = build_state_with_projection(projection);

    let context = egui::Context::default();
    let mut output = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        output = Some(
            state
                .show(ui)
                .expect("projection should render without proposal port"),
        );
    });
    platform_output.textures_delta.clear();

    let output = output.expect("show should emit output");
    assert!(!state.active_reveal_pending);
    assert!(output.paint_plan.operations.len() >= 2);
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert_eq!(state.projection.revision, 1);
}

#[test]
fn show_projection_renders_navigation_and_preserves_scroll_state() {
    let projection = build_projection_with_navigation();
    let mut state = build_state_with_projection(projection);

    let context = egui::Context::default();
    let mut output = None;
    let mut active_reveal_pending = false;
    let mut platform_output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(
                    RETAINED_TEST_VIEWPORT_WIDTH_PX,
                    RETAINED_TEST_VIEWPORT_HEIGHT_PX,
                ),
            )),
            ..Default::default()
        },
        |ui| {
            output = Some(
                state
                    .show_projection(
                        ui,
                        &build_projection_with_navigation(),
                        &mut active_reveal_pending,
                        0.0,
                    )
                    .expect("projection render path should not fail"),
            );
        },
    );
    platform_output.textures_delta.clear();

    let output = output.expect("show_projection should emit output");
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
    assert!(!active_reveal_pending);
    assert!(!output.paint_plan.operations.is_empty());
    assert!(output.overlay_paint_plan.is_none());
    assert_eq!(output.horizontal_scroll_offset, 0.0);
}

#[test]
fn show_preserves_retained_projection_and_scroll_when_real_tab_raster_fails() {
    let mut state = build_state_with_projection(build_projection_with_reveal());
    let context = egui::Context::default();
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        state
            .show(ui)
            .expect("valid projection should warm the retained renderer");
    });
    output.textures_delta.clear();

    state.horizontal_scroll_offset = 7.0;
    state.projection =
        TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"invalid-corr")).tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"empty-tab"),
                TabStripText::new("W".repeat(2048)),
            ),
        );
    let mut observed = None;
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        observed = Some(state.show(ui));
    });
    output.textures_delta.clear();

    assert!(matches!(
        observed.expect("invalid projection frame should execute"),
        Err(TabStripRetainedError::Raster(_))
    ));
    assert_eq!(state.projection.revision, 9);
    assert_eq!(state.horizontal_scroll_offset, 7.0);
}

#[test]
fn show_propagates_root_group_raster_failure() {
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"invalid-group-correlation"),
    )
    .group(TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"invalid-group"),
        TabStripText::new("W".repeat(2048)),
    ));
    let mut state = build_state_with_projection(projection);
    let context = egui::Context::default();
    let mut observed = None;
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        observed = Some(state.show(ui));
    });
    output.textures_delta.clear();

    assert!(matches!(
        observed.expect("invalid group frame should execute"),
        Err(TabStripRetainedError::Raster(_))
    ));
}

#[test]
fn show_projection_propagates_fallback_tab_and_group_raster_errors() {
    let correlation = TabStripCorrelation::from_opaque_bytes(b"oversized");
    let oversized_tab =
        TabStripProjection::new(4, correlation.clone()).tab(TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"oversized-tab"),
            TabStripText::new("W".repeat(2048)),
        ));
    let oversized_group =
        TabStripProjection::new(5, correlation).group(TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"oversized-group"),
            TabStripText::new("W".repeat(2048)),
        ));
    let mut state = build_state_with_projection(build_projection_with_navigation());
    let context = egui::Context::default();
    for mut projection in [oversized_tab, oversized_group] {
        projection.root_items.clear();
        let mut result = None;
        let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
            result = Some(state.show_projection(ui, &projection, &mut false, 0.0));
        });
        output.textures_delta.clear();
        assert!(matches!(
            result.expect("descriptor fallback frame should execute"),
            Err(TabStripRetainedError::Raster(_))
        ));
    }
}
