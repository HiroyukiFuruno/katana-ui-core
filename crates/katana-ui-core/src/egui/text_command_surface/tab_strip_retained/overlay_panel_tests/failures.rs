use super::*;

use crate::egui::text_command_surface::TabStripTabCapabilities;

#[test]
fn overlay_panel_propagates_real_oversized_label_raster_failure_after_warm_frame() {
    let mut state = build_state();
    let context = egui::Context::default();
    let valid = vec![TabStripMenuEntry::action(
        TabStripText::new("valid"),
        TabStripText::new("valid"),
        TabStripMenuOperation::RequestClose,
    )];
    let mut output = context.run_ui(overlay_input(Vec::new()), |ui| {
        state
            .render_overlay_panel(
                ui,
                &valid,
                "raster-transition",
                egui::pos2(10.0, 10.0),
                0,
                None,
                &mut Vec::new(),
            )
            .expect("valid label should warm the real overlay raster route");
    });
    output.textures_delta.clear();

    let invalid = vec![TabStripMenuEntry::action(
        TabStripText::new("W".repeat(2048)),
        TabStripText::new("empty label"),
        TabStripMenuOperation::RequestClose,
    )];
    let mut observed = None;
    let mut output = context.run_ui(overlay_input(Vec::new()), |ui| {
        observed = Some(state.render_overlay_panel(
            ui,
            &invalid,
            "raster-transition",
            egui::pos2(10.0, 10.0),
            0,
            None,
            &mut Vec::new(),
        ));
    });
    output.textures_delta.clear();

    assert!(matches!(
        observed.expect("invalid frame should execute the overlay panel"),
        Err(TabStripRetainedError::Raster(_))
    ));
}

#[test]
fn overlay_tree_resets_submenu_path_when_childless_submenu_is_targeted() {
    let mut state = build_state();
    let entries = vec![TabStripMenuEntry::submenu(
        TabStripText::new("submenu"),
        TabStripText::new("submenu"),
    )];

    let context = egui::Context::default();
    let mut outcome = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        outcome = Some(
            state
                .render_overlay_tree(ui, &entries, "root", egui::pos2(10.0, 10.0), vec![0], &[])
                .expect("childless submenu should stay inside tree bounds"),
        );
    });
    platform_output.textures_delta.clear();

    let outcome = outcome.expect("overlay outcome should be produced");
    assert_eq!(outcome.submenu_path, Vec::<usize>::new());
    assert!(!outcome.closed);
    assert!(outcome.paint_plan.surface_bounds.width > 0);
    assert!(outcome.paint_plan.surface_bounds.height > 0);
}

fn settle_close_panel(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    entries: &[TabStripMenuEntry],
    pointer: egui::Pos2,
) {
    let viewport = Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(
            SUBMENU_TEST_VIEWPORT_WIDTH_PX,
            SUBMENU_TEST_VIEWPORT_HEIGHT_PX,
        ),
    ));
    for _ in 0..2 {
        render_panel_frame(
            context,
            state,
            entries,
            Vec::new(),
            viewport,
            "root-tab-0-menu",
        )
        .expect("overlay should settle before pointer input");
    }
    assert_foreground_pointer(context, pointer);
}

#[path = "failures/overlay_missing_pointer.rs"]
mod overlay_missing_pointer;
use overlay_missing_pointer::assert_foreground_pointer;
