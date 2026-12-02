use super::*;

#[test]
fn show_projection_propagates_real_drag_release_without_a_port() {
    let projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"drag-corr"));
    let mut state = build_state_with_projection(TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"drag-corr"),
    ));
    let context = egui::Context::default();
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        state
            .show_projection(ui, &projection, &mut false, 0.0)
            .expect("idle drag frame should render");
    });
    output.textures_delta.clear();

    state.drag = Some(super::super::super::TabStripDragState {
        center_offset_x: 0.0,
        ghost_width: 0.0,
        source: TabStripTabTarget::from_opaque_bytes(b"drag-source"),
        origin: None,
        label: TabStripText::new("drag"),
        pointer: egui::pos2(20.0, 10.0),
    });
    state.drag_release_pending = true;
    let mut observed = None;
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        observed = Some(state.show_projection(ui, &projection, &mut false, 0.0));
    });
    output.textures_delta.clear();

    assert!(matches!(
        observed.expect("drag release frame should execute"),
        Err(TabStripRetainedError::MissingPort)
    ));
}
