use super::*;

const NARROW_VIEWPORT_WIDTH: f32 = 500.0;
const NORMAL_VIEWPORT_WIDTH: f32 = 800.0;
const THIRD_CRUMB_X: f32 = CRUMB_WIDTH * 2.0;
const NARROW_SUBMENU_X: f32 = 60.0;
const NORMAL_SUBMENU_X: f32 = 500.0;
const ROOT_CLICK: egui::Pos2 = egui::pos2(350.0, 15.0);
const BRANCH_CLICK: egui::Pos2 = egui::pos2(390.0, 45.0);
const LEAF_CLICK: egui::Pos2 = egui::pos2(170.0, 45.0);

#[test]
fn submenu_flips_left_within_narrow_viewport_and_remains_clickable() {
    let viewport = viewport(NARROW_VIEWPORT_WIDTH);
    assert_submenu_bounds(viewport, NARROW_SUBMENU_X);
    assert_pointer_navigation(viewport);
}

#[test]
fn keyboard_navigation_keeps_three_levels_reachable_in_narrow_and_normal_viewports() {
    for (viewport, expected_submenu_x) in [
        (viewport(NARROW_VIEWPORT_WIDTH), NARROW_SUBMENU_X),
        (viewport(NORMAL_VIEWPORT_WIDTH), NORMAL_SUBMENU_X),
    ] {
        assert_keyboard_navigation(viewport, expected_submenu_x);
    }
}

fn viewport(width: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, BREADCRUMB_HEIGHT_LIMIT))
}

fn nested_lease() -> BreadcrumbProjectionLease {
    BreadcrumbProjectionLease::new(
        vec![
            NavigationEntry::new("first", "First", "First"),
            NavigationEntry::new("second", "Second", "Second"),
            NavigationEntry::new("root", "Root", "Root").child(
                NavigationEntry::new("branch", "Branch", "Branch").child(
                    NavigationEntry::new("leaf", "Leaf", "Leaf").target(
                        super::super::super::navigation_projection::NavigationTarget::new("leaf"),
                    ),
                ),
            ),
        ],
        Port,
    )
}

fn paths() -> (Vec<String>, Vec<String>, Vec<String>) {
    (
        vec!["root".to_owned()],
        vec!["root".to_owned(), "branch".to_owned()],
        vec!["root".to_owned(), "branch".to_owned(), "leaf".to_owned()],
    )
}

fn branch_row() -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(THIRD_CRUMB_X, BREADCRUMB_HEIGHT),
        egui::vec2(MENU_WIDTH, BREADCRUMB_HEIGHT),
    )
}

fn assert_submenu_bounds(viewport: egui::Rect, expected_x: f32) {
    let submenu = menu_bounds(viewport, 1, branch_row(), MenuPlacement::Submenu);
    assert_eq!(submenu.left(), expected_x);
    assert!(viewport.contains_rect(submenu));
}

fn assert_pointer_navigation(viewport: egui::Rect) {
    let context = egui::Context::default();
    let mut lease = nested_lease();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let _ = frame_in(&context, &mut lease, &style, viewport, Vec::new());
    click_root(&context, &mut lease, &style, viewport);
    click_branch(&context, &mut lease, &style, viewport);
    click_leaf(&context, &mut lease, &style, viewport);
}

fn click_root(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    viewport: egui::Rect,
) {
    let (_, output) = frame_in(context, lease, style, viewport, primary_click(ROOT_CLICK));
    assert!(output.submissions.is_empty());
    assert_eq!(lease.open_path, vec!["root".to_owned()]);
}

fn click_branch(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    viewport: egui::Rect,
) {
    let (_, output) = frame_in(context, lease, style, viewport, primary_click(BRANCH_CLICK));
    assert!(output.submissions.is_empty());
    assert_eq!(
        lease.open_path,
        vec!["root".to_owned(), "branch".to_owned()]
    );
}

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

fn assert_keyboard_navigation(viewport: egui::Rect, expected_submenu_x: f32) {
    let context = egui::Context::default();
    let mut lease = nested_lease();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let (root, branch, leaf) = paths();
    let _ = frame_in(&context, &mut lease, &style, viewport, Vec::new());
    open_menu_by_keyboard(&context, &mut lease, &style, viewport, &root);
    open_menu_by_keyboard(&context, &mut lease, &style, viewport, &branch);
    assert_submenu_bounds(viewport, expected_submenu_x);
    submit_leaf_by_keyboard(&context, &mut lease, &style, viewport, &leaf);
}

fn open_menu_by_keyboard(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    viewport: egui::Rect,
    path: &[String],
) {
    focus_entry(context, viewport, lease.identity, path);
    let (_, output) = frame_in(context, lease, style, viewport, key(egui::Key::ArrowRight));
    assert!(output.submissions.is_empty());
    assert_eq!(lease.open_path, path);
}

fn submit_leaf_by_keyboard(
    context: &egui::Context,
    lease: &mut BreadcrumbProjectionLease,
    style: &TextCommandSurfaceStyle,
    viewport: egui::Rect,
    path: &[String],
) {
    focus_entry(context, viewport, lease.identity, path);
    let (_, output) = frame_in(context, lease, style, viewport, key(egui::Key::Enter));
    assert_eq!(output.submissions.len(), 1);
    assert_eq!(output.submissions[0].target.as_str(), "leaf");
    assert!(lease.open_path.is_empty());
}

fn primary_click(point: egui::Pos2) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::PointerMoved(point)];
    events.extend(
        [true, false]
            .into_iter()
            .map(|pressed| egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }),
    );
    events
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

fn focus_entry(context: &egui::Context, bounds: egui::Rect, generation: u64, path: &[String]) {
    let id = entry_id(context, bounds, generation, path);
    context.memory_mut(|memory| memory.request_focus(id));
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
