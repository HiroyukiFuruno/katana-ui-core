use super::*;
use crate::egui::text_command_surface::TabStripTabCapabilities;

#[test]
fn overlay_tree_propagates_real_missing_port_after_pointer_press_and_release() {
    let projection = missing_port_menu_projection();
    let mut state = build_state_from_lease(TabStripProjectionLease::new(projection));
    let entries = vec![close_entry()];
    let context = egui::Context::default();
    let first = render_tree_frame(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        "root-tab-0-menu",
    )
    .expect("initial menu frame should render");
    let pointer = first_row_center(&first.paint_plan.operations);

    settle_tree_overlay(&context, &mut state, &entries, pointer);

    let press = egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    };
    render_tree_frame(
        &context,
        &mut state,
        &entries,
        vec![egui::Event::PointerMoved(pointer), press],
        "root-tab-0-menu",
    )
    .expect("pointer press should be retained until release");

    let release = egui::Event::PointerButton {
        pos: pointer,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    };
    assert!(matches!(
        render_tree_frame(
            &context,
            &mut state,
            &entries,
            vec![egui::Event::PointerMoved(pointer), release],
            "root-tab-0-menu"
        ),
        Err(TabStripRetainedError::MissingPort)
    ));
}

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

#[test]
fn overlay_panel_closes_when_action_row_is_activated() {
    let mut state = close_panel_state();
    let entries = vec![close_entry()];

    let row_x = 10.0 + 8.0 + 20.0;
    let row_y = 10.0 + 8.0 + 14.0;
    let pointer = egui::pos2(row_x, row_y);

    let context = egui::Context::default();
    settle_close_panel(&context, &mut state, &entries, pointer);
    let (panel, operations) = render_panel_frame(
        &context,
        &mut state,
        &entries,
        vec![
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: pointer,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                SUBMENU_TEST_VIEWPORT_WIDTH_PX,
                SUBMENU_TEST_VIEWPORT_HEIGHT_PX,
            ),
        )),
        "root-tab-0-menu",
    )
    .expect("activated overlay entry should render");
    assert!(panel.closed);
    assert!(!operations.is_empty());
}

fn close_entry() -> TabStripMenuEntry {
    TabStripMenuEntry::action(
        TabStripText::new("close"),
        TabStripText::new("close"),
        TabStripMenuOperation::RequestClose,
    )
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

fn settle_tree_overlay(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    entries: &[TabStripMenuEntry],
    pointer: egui::Pos2,
) {
    for _ in 0..2 {
        render_tree_frame(context, state, entries, Vec::new(), "root-tab-0-menu")
            .expect("overlay should settle before pointer input");
    }
    assert_foreground_pointer(context, pointer);
}

fn assert_foreground_pointer(context: &egui::Context, pointer: egui::Pos2) {
    assert!(
        context
            .layer_id_at(pointer)
            .is_some_and(|layer| layer.order == egui::Order::Foreground)
    );
}

fn missing_port_menu_projection() -> TabStripProjection {
    TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-with-missing-port-menu"),
            TabStripText::new("tab"),
        )
        .capabilities(TabStripTabCapabilities::new().closeable(true))
        .context_menu(TabStripContextMenuPresentation::new().entry(close_entry())),
    )
}

fn close_panel_state() -> TabStripRetainedState {
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .tab(
            TabStripTabDescriptor::new(
                TabStripTabTarget::from_opaque_bytes(b"tab-with-menu"),
                TabStripText::new("tab"),
            )
            .capabilities(TabStripTabCapabilities::new().closeable(true))
            .context_menu(TabStripContextMenuPresentation::new().entry(close_entry())),
        );
    build_state_from_lease(TabStripProjectionLease::new(projection).with_proposal_port(NullPort))
}
