use super::*;

const TAB_COUNT: usize = 12;

fn scrollable_projection() -> TabStripProjection {
    let mut projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"));
    for index in 0..TAB_COUNT {
        projection = projection.tab(TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(format!("tab-{index}").as_bytes()),
            TabStripText::new(format!("Wide tab {index}")),
        ));
    }
    projection
}

#[test]
fn retained_scroll_offset_clamps_before_next_frame_persistence() {
    let mut state = build_state_with_projection(scrollable_projection());
    state.horizontal_scroll_offset = 10_000.0;
    let context = egui::Context::default();
    let mut output = context.run_ui(retained_input(Vec::new()), |ui| {
        state.show(ui).expect("scrollable tab strip should render");
    });
    output.textures_delta.clear();

    assert!(state.horizontal_scroll_offset.is_finite());
    assert!((0.0..10_000.0).contains(&state.horizontal_scroll_offset));
}
