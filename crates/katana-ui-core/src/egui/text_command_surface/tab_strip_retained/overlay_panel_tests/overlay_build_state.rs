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

pub(super) fn overlay_input(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        events,
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                OVERLAY_TEST_VIEWPORT_WIDTH_PX,
                OVERLAY_TEST_VIEWPORT_HEIGHT_PX,
            ),
        )),
        ..Default::default()
    }
}

#[test]
fn overlay_panel_uses_disabled_row_sense() {
    let mut state = build_state();
    let entries = vec![
        TabStripMenuEntry::action(
            TabStripText::new("disabled"),
            TabStripText::new("disabled"),
            TabStripMenuOperation::RequestClose,
        )
        .enabled(false),
    ];

    let context = egui::Context::default();
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        let mut operations = Vec::new();
        let panel = state
            .render_overlay_panel(
                ui,
                &entries,
                "root",
                egui::pos2(10.0, 10.0),
                0,
                None,
                &mut operations,
            )
            .expect("disabled row should render");
        assert!(!panel.closed);
        assert!(panel.open_submenu.is_none());
        assert!(!operations.is_empty());
    });
    platform_output.textures_delta.clear();
}

#[test]
fn overlay_tree_truncates_submenu_path_when_deeper_node_is_missing() {
    let mut state = build_state();
    let entries = vec![
        TabStripMenuEntry::submenu(TabStripText::new("submenu"), TabStripText::new("submenu"))
            .child(TabStripMenuEntry::action(
                TabStripText::new("leaf"),
                TabStripText::new("leaf"),
                TabStripMenuOperation::RequestClose,
            )),
    ];

    let context = egui::Context::default();
    let mut outcome = None;
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        let result = state
            .render_overlay_tree(
                ui,
                &entries,
                "root",
                egui::pos2(10.0, 10.0),
                vec![0, 7],
                &[],
            )
            .expect("overlay traversal should be recoverable");
        outcome = Some(result);
    });
    platform_output.textures_delta.clear();

    assert_eq!(
        outcome.expect("run_ui produced outcome").submenu_path,
        vec![0]
    );
}

#[test]
fn overlay_tree_is_fail_closed_by_external_click_when_no_protected_bounds() {
    let mut state = build_state();
    let entries = vec![TabStripMenuEntry::action(
        TabStripText::new("outside click target"),
        TabStripText::new("outside click target"),
        TabStripMenuOperation::RequestClose,
    )];
    let context = egui::Context::default();
    let mut outcome = None;
    let mut platform_output = context.run_ui(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: egui::pos2(1.0, 1.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(
                    SUBMENU_TEST_VIEWPORT_WIDTH_PX,
                    SUBMENU_TEST_VIEWPORT_HEIGHT_PX,
                ),
            )),
            ..Default::default()
        },
        |ui| {
            let result = state
                .render_overlay_tree(
                    ui,
                    &entries,
                    "root",
                    egui::pos2(100.0, 100.0),
                    Vec::new(),
                    &[],
                )
                .expect("overlay traversal should be recoverable");
            outcome = Some(result);
        },
    );
    platform_output.textures_delta.clear();

    assert!(outcome.expect("run_ui produced outcome").closed);
}
