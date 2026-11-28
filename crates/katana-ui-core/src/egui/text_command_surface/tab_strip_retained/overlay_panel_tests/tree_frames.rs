use super::*;
use crate::render_model::UiRect;

const OVERLAY_TREE_ANCHOR: egui::Pos2 = egui::pos2(10.0, 10.0);

#[test]
fn overlay_tree_with_no_entries_returns_empty_closed_surface() {
    let mut state = build_state();
    let context = egui::Context::default();
    let entries = vec![TabStripMenuEntry::action(
        TabStripText::new("present"),
        TabStripText::new("present"),
        TabStripMenuOperation::RequestClose,
    )];
    let populated = render_tree(
        &context,
        &mut state,
        &entries,
        Vec::new(),
        "empty-transition",
    );
    assert!(populated.paint_plan.surface_bounds.width > 0);

    let outcome = render_tree(&context, &mut state, &[], Vec::new(), "empty-transition");
    assert!(outcome.closed);
    assert_eq!(outcome.submenu_path, Vec::<usize>::new());
    assert_eq!(outcome.paint_plan.surface_bounds, UiRect::new(0, 0, 0, 0));
    assert!(outcome.paint_plan.operations.is_empty());
}

#[test]
fn overlay_tree_opens_hovered_submenu_across_real_pointer_frames() {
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
    let first = render_tree(&context, &mut state, &entries, Vec::new(), "submenu-tree");
    let cursor = first_row_center(&first.paint_plan.operations);
    let pointer_moved = render_tree(
        &context,
        &mut state,
        &entries,
        vec![egui::Event::PointerMoved(cursor)],
        "submenu-tree",
    );
    assert!(pointer_moved.paint_plan.surface_bounds.width > 0);
    let hovered = render_tree(
        &context,
        &mut state,
        &entries,
        vec![
            egui::Event::PointerMoved(cursor),
            egui::Event::PointerButton {
                pos: cursor,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: cursor,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        "submenu-tree",
    );
    assert_eq!(hovered.submenu_path, vec![0]);
    assert!(hovered.paint_plan.surface_bounds.width > OVERLAY_WIDTH_PX.round() as u32);
}

fn render_tree(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    entries: &[TabStripMenuEntry],
    events: Vec<egui::Event>,
    path: &str,
) -> TabStripOverlayOutcome {
    let mut outcome = None;
    let mut output = context.run_ui(overlay_input(events), |ui| {
        outcome = Some(
            state
                .render_overlay_tree(ui, entries, path, OVERLAY_TREE_ANCHOR, Vec::new(), &[])
                .expect("overlay tree frame should render"),
        );
    });
    output.textures_delta.clear();
    outcome.expect("overlay tree frame should produce an outcome")
}
