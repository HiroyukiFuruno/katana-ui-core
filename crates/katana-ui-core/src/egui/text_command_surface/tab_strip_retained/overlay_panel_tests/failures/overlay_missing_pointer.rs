use super::*;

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

pub(super) fn close_entry() -> TabStripMenuEntry {
    TabStripMenuEntry::action(
        TabStripText::new("close"),
        TabStripText::new("close"),
        TabStripMenuOperation::RequestClose,
    )
}

pub(super) fn settle_tree_overlay(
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

pub(super) fn assert_foreground_pointer(context: &egui::Context, pointer: egui::Pos2) {
    assert!(
        context
            .layer_id_at(pointer)
            .is_some_and(|layer| layer.order == egui::Order::Foreground)
    );
}

pub(super) fn missing_port_menu_projection() -> TabStripProjection {
    TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab-with-missing-port-menu"),
            TabStripText::new("tab"),
        )
        .capabilities(TabStripTabCapabilities::new().closeable(true))
        .context_menu(TabStripContextMenuPresentation::new().entry(close_entry())),
    )
}

pub(super) fn close_panel_state() -> TabStripRetainedState {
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
