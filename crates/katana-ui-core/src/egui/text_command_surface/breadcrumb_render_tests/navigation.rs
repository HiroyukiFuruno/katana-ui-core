use super::*;

const NARROW_VIEWPORT_WIDTH: f32 = 500.0;

const NORMAL_VIEWPORT_WIDTH: f32 = 800.0;

const THIRD_CRUMB_X: f32 = CRUMB_WIDTH * 2.0;

const NARROW_SUBMENU_X: f32 = 60.0;

const NORMAL_SUBMENU_X: f32 = 500.0;

const ROOT_CLICK: egui::Pos2 = egui::pos2(350.0, 15.0);

const BRANCH_CLICK: egui::Pos2 = egui::pos2(390.0, 45.0);

const LEAF_CLICK: egui::Pos2 = egui::pos2(170.0, 45.0);

fn click_leaf(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    viewport: egui::Rect,
) {
    let (_, output) = frame_in(context, lease, style, viewport, primary_click(LEAF_CLICK));
    assert_eq!(output.submissions.len(), 1);
    assert_eq!(output.submissions[0].target.as_str(), "leaf");
    assert!(lease.open_path.is_empty());
}

fn key(key: egui::Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]
}

fn entry_id(
    context: &egui::Context,
    bounds: egui::Rect,
    generation: u64,
    path: &[String],
) -> egui::Id {
    let mut id = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(bounds),
            ..Default::default()
        },
        |ui| id = Some(ui.make_persistent_id(("kuc.breadcrumb", generation, path))),
    );
    output.textures_delta.clear();
    id.expect("breadcrumb entry id")
}

#[path = "navigation/keyboard_navigation_assert.rs"]
mod keyboard_navigation_assert;
use keyboard_navigation_assert::primary_click;
