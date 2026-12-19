use super::*;

impl TabStripProposalPort for NullPort {
    fn forward_proposal(
        &mut self,
        _proposal: crate::egui::text_command_surface::tab_strip_proposal_port::TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Ok(())
    }
}

pub(super) fn first_row_center(operations: &[TabStripPaintOperation]) -> egui::Pos2 {
    let Some(bounds) = operations
        .iter()
        .find_map(|operation| match operation.kind {
            TabStripPaintOperationKind::Fill { bounds, color_rgba }
                if color_rgba == OVERLAY_BACKGROUND_RGBA
                    && bounds.width < OVERLAY_WIDTH_PX.round() as u32 =>
            {
                Some(bounds)
            }
            _ => None,
        })
    else {
        panic!("overlay row fill operation should be present");
    };
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

pub(super) fn render_tree_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    entries: &[TabStripMenuEntry],
    events: Vec<egui::Event>,
    path: &str,
) -> Result<TabStripOverlayOutcome, TabStripRetainedError> {
    let mut result = None;
    let mut output = context.run_ui(overlay_input(events), |ui| {
        result = Some(state.render_overlay_tree(
            ui,
            entries,
            path,
            OVERLAY_TEST_ANCHOR,
            Vec::new(),
            &[],
        ));
    });
    output.textures_delta.clear();
    result.expect("overlay tree frame should execute")
}

pub(super) fn render_panel_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    entries: &[TabStripMenuEntry],
    events: Vec<egui::Event>,
    screen_rect: Option<egui::Rect>,
    path: &str,
) -> Result<(TabStripOverlayPanel, Vec<TabStripPaintOperation>), TabStripRetainedError> {
    let mut result = None;
    let mut input = overlay_input(events);
    input.screen_rect = screen_rect;
    let mut output = context.run_ui(input, |ui| {
        let mut operations = Vec::new();
        result = Some(
            state
                .render_overlay_panel(
                    ui,
                    entries,
                    path,
                    OVERLAY_TEST_ANCHOR,
                    0,
                    None,
                    &mut operations,
                )
                .map(|panel| (panel, operations)),
        );
    });
    output.textures_delta.clear();
    result.expect("overlay panel frame should execute")
}

#[test]
fn overlay_tree_is_fail_closed_when_click_is_outside_panel_and_protected_bounds() {
    let mut state = build_state();
    let entries = vec![TabStripMenuEntry::action(
        TabStripText::new("outside protected bounds"),
        TabStripText::new("outside protected bounds"),
        TabStripMenuOperation::RequestClose,
    )];
    let protected = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(20.0, 20.0));
    let context = egui::Context::default();
    let mut outcome = None;
    let mut platform_output = context.run_ui(
        overlay_input(vec![egui::Event::PointerButton {
            pos: egui::pos2(1.0, 1.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }]),
        |ui| {
            outcome = Some(
                state
                    .render_overlay_tree(
                        ui,
                        &entries,
                        "root-with-protected-bounds",
                        egui::pos2(100.0, 100.0),
                        Vec::new(),
                        &[protected],
                    )
                    .expect("overlay traversal should be recoverable"),
            );
        },
    );
    platform_output.textures_delta.clear();

    assert!(outcome.expect("run_ui produced outcome").closed);
}
