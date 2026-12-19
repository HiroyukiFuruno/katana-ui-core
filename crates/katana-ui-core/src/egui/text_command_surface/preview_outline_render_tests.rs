use super::super::navigation_projection::{
    NavigationActionPort, NavigationEntry, NavigationPort, NavigationPortError, NavigationTarget,
};

use super::super::preview_controls_state::PreviewPanelState;

use super::*;

const OUTLINE_WIDTH: f32 = 240.0;

const OUTLINE_HEIGHT: f32 = 44.0;

struct Port;

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn primary_click(point: egui::Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn tree_hit_fallback_and_missing_target_do_not_create_a_submission() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let active = std::rc::Rc::new(std::cell::Cell::new(true));
    let port = NavigationPort::new(&active, Port);
    let entry = NavigationEntry::new("passive", "Passive", "Passive outline row");
    let path = vec!["outline".to_string(), "passive".to_string()];
    let mut state = PreviewPanelState::default();
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        let mut painter = NavigationPainter::new();
        let mut plan = paint_plan(outline_bounds());
        let render = outline(ui, &mut painter, &mut plan, &style, &port);
        let selectable_tree = TreeView::new("").item(TreeNode::new("passive", "Passive", 0));
        let selected = render
            .activate_row_at(
                &selectable_tree,
                &path,
                &entry,
                &mut state,
                OutlineViewport {
                    bounds: outline_bounds(),
                    scroll_offset: 0.0,
                },
                egui::pos2(0.0, 0.0),
            )
            .is_none();
        let fallback = render
            .activate_row_at(
                &TreeView::new(""),
                &path,
                &entry,
                &mut state,
                OutlineViewport {
                    bounds: outline_bounds(),
                    scroll_offset: 0.0,
                },
                egui::pos2(0.0, TreeView::row_height() as f32),
            )
            .is_none();
        assert!(selected && fallback);
    });
}

#[path = "preview_outline_scroll_tests.rs"]
mod preview_outline_scroll_tests;

#[path = "preview_outline_coverage_tests.rs"]
mod preview_outline_coverage_tests;

#[path = "preview_outline_render_tests/outline_bounds_wheel.rs"]
mod outline_bounds_wheel;
use outline_bounds_wheel::{
    outline, outline_bounds, outline_scroll_node, paint_plan, raw_input, scroll_request,
    show_frame, wheel, wheel_with_unit,
};
