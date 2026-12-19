use super::super::navigation_projection::{NavigationActionPort, NavigationPortError};

use super::*;

use crate::egui::text_command_surface::TextCommandSurfaceStyle;

struct Port;

const BREADCRUMB_WIDTH: f32 = CRUMB_WIDTH;

const BREADCRUMB_HEIGHT_LIMIT: f32 = BREADCRUMB_HEIGHT * 3.0;

#[test]
fn crumbs_stop_before_creating_a_nonpositive_width_control() {
    let context = egui::Context::default();
    let mut lease =
        BreadcrumbProjectionLease::new(vec![NavigationEntry::new("one", "One", "One")], Port);
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut result = None;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(show(
            ui,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::ZERO),
            &mut lease,
            &style,
        ));
    });

    let output = result.expect("render result").expect("zero-width render");
    assert!(output.submissions.is_empty());
    assert!(output.plan.operations.is_empty());
}

#[test]
fn nested_crumb_accesskit_path_opens_each_menu_and_submits_the_leaf() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut lease = BreadcrumbProjectionLease::new(
        vec![NavigationEntry::new("root", "Root", "Root").child(
            NavigationEntry::new("branch", "Branch", "Branch").child(
                NavigationEntry::new("leaf", "Leaf", "Leaf").target(
                    super::super::navigation_projection::NavigationTarget::new("leaf"),
                ),
            ),
        )],
        Port,
    );
    let style = TextCommandSurfaceStyle::standard().expect("style");

    let (initial, _) = frame(&context, &mut lease, &style, Vec::new());
    let root_node = button_node(&initial, "Root");
    let (root_frame, root) = activate(&context, &mut lease, &style, root_node);
    assert!(root.submissions.is_empty());
    let branch_node = button_node(&root_frame, "Branch");
    let (branch_frame, branch) = activate(&context, &mut lease, &style, branch_node);
    assert!(branch.submissions.is_empty());
    let leaf_node = button_node(&branch_frame, "Leaf");
    let (_, leaf) = activate(&context, &mut lease, &style, leaf_node);

    assert_eq!(leaf.submissions.len(), 1);
    assert_eq!(leaf.submissions[0].target.as_str(), "leaf");
    assert!(lease.open_path.is_empty());
}

#[path = "breadcrumb_render_tests/navigation.rs"]
mod navigation;

#[path = "breadcrumb_render_tests/breadcrumb_frame_accesskit.rs"]
mod breadcrumb_frame_accesskit;
use breadcrumb_frame_accesskit::{activate, button_node, frame, frame_in};
