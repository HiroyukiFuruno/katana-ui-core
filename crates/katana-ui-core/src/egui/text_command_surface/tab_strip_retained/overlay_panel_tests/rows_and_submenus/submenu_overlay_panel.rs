use super::*;

#[test]
fn overlay_panel_records_separator_and_checked_rows() {
    let mut state = build_state();
    let entries = vec![
        TabStripMenuEntry::separator(),
        TabStripMenuEntry::action(
            TabStripText::new("checked"),
            TabStripText::new("checked"),
            TabStripMenuOperation::RequestClose,
        )
        .checked(true),
    ];

    let context = egui::Context::default();
    let mut panel = None;
    let mut operations = Vec::new();
    let mut platform_output = context.run_ui(egui::RawInput::default(), |ui| {
        panel = Some(
            state
                .render_overlay_panel(
                    ui,
                    &entries,
                    "root",
                    egui::pos2(10.0, 10.0),
                    0,
                    None,
                    &mut operations,
                )
                .expect("overlay panel should render"),
        );
    });
    platform_output.textures_delta.clear();

    let panel = panel.expect("panel rendered");
    assert_eq!(panel.row_positions.len(), 2);
    assert!(!panel.closed);
    assert!(panel.open_submenu.is_none());
    assert!(operations.len() >= 4);
}

#[test]
fn overlay_panel_opens_submenu_when_child_entry_is_hovered() {
    let mut state = build_state();
    let entries = submenu_entries();

    let context = egui::Context::default();
    let (_panel, mut operations) = render_panel_frame(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        submenu_viewport(),
        "root",
    )
    .expect("overlay panel should render");
    let cursor = submenu_row_center(&operations);
    operations.clear();

    let mut last_frame_output = None;
    for events in submenu_attempts(cursor) {
        let (panel, frame_operations) = render_panel_frame(
            &context,
            &mut state,
            &entries,
            events,
            submenu_viewport(),
            "root",
        )
        .expect("overlay panel should render");
        operations = frame_operations;
        last_frame_output = Some(panel);
        if last_frame_output
            .as_ref()
            .is_some_and(|frame| frame.open_submenu.is_some())
        {
            break;
        }
    }
    let Some(panel) = last_frame_output else {
        panic!("overlay panel should render on hover attempts");
    };
    assert!(
        panel.bounds.contains(cursor),
        "panel={:?}, cursor={:?}",
        panel.bounds,
        cursor
    );
    assert_eq!(panel.open_submenu, Some(0));
    assert!(!panel.closed);
    assert!(!operations.is_empty());
}

pub(super) fn submenu_entries() -> Vec<TabStripMenuEntry> {
    vec![
        TabStripMenuEntry::submenu(TabStripText::new("submenu"), TabStripText::new("submenu"))
            .child(TabStripMenuEntry::action(
                TabStripText::new("leaf"),
                TabStripText::new("leaf"),
                TabStripMenuOperation::RequestClose,
            )),
    ]
}

pub(super) fn submenu_viewport() -> Option<egui::Rect> {
    Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(
            SUBMENU_TEST_VIEWPORT_WIDTH_PX,
            SUBMENU_TEST_VIEWPORT_HEIGHT_PX,
        ),
    ))
}

pub(super) fn submenu_row_center(operations: &[TabStripPaintOperation]) -> egui::Pos2 {
    let row = operations
        .iter()
        .filter_map(|entry| match entry.kind {
            TabStripPaintOperationKind::Fill { bounds, .. } => Some(bounds),
            _ => None,
        })
        .nth(1)
        .unwrap_or_else(|| {
            panic!(
                "expected row paint operation; operations: {}",
                operations.len()
            )
        });
    egui::pos2(
        (row.x as f32) + (row.width as f32) * ROW_CENTER_FACTOR,
        (row.y as f32) + (row.height as f32) * ROW_CENTER_FACTOR,
    )
}

pub(super) fn localized_submenu_entries() -> Vec<TabStripMenuEntry> {
    vec![
        TabStripMenuEntry::submenu(TabStripText::new("親⭐️"), TabStripText::new("親⭐️")).child(
            TabStripMenuEntry::action(
                TabStripText::new("子"),
                TabStripText::new("子"),
                TabStripMenuOperation::RequestClose,
            ),
        ),
    ]
}
