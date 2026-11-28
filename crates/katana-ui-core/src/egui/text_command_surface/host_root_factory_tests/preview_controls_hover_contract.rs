use super::super::*;
use super::{
    input_actions::{activate, key, node},
    navigation_contract::{Forwarder, frame, frame_at},
    preview_controls_contract::projection,
};
use std::{cell::RefCell, rc::Rc};

fn setup() -> (
    egui::Context,
    EguiTextCommandSurfaceHostRoot,
    egui::FullOutput,
) {
    let ctx = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1, Rc::new(RefCell::new(Vec::new()))))
        .expect("root");
    let (_, full) = frame_at(&ctx, &mut root, vec![], Some(0.0));
    (ctx, root, full)
}
fn point(full: &egui::FullOutput, label: &str) -> egui::Pos2 {
    let (_, bounds) = node(full, label);
    egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    )
}
fn hover(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    position: egui::Pos2,
    time: f64,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    frame_at(
        ctx,
        root,
        vec![egui::Event::PointerMoved(position)],
        Some(time),
    )
}
fn contains(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .expect("AX")
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some(label))
}

#[test]
fn root_preview_hover_uses_input_time_and_pinned_panel_survives_pointer_leave() {
    let (ctx, mut root, initial) = setup();
    let anchor = point(&initial, "show outline");
    let (_, pending) = hover(&ctx, &mut root, anchor, 0.01);
    assert!(!contains(&pending, "outline parent"));
    let (outline, opened) = hover(&ctx, &mut root, anchor, 0.5);
    assert!(contains(&opened, "outline parent"));
    assert!(contains(&opened, "固定"));
    let (_, pinned) = activate(&ctx, &mut root, &opened, "固定", "accesskit");
    let (_, outside) = hover(&ctx, &mut root, egui::pos2(10.0, 10.0), 0.7);
    assert!(contains(&outside, "outline parent"));
    let (empty, neighbor) = activate(&ctx, &mut root, &pinned, "show empty outline", "accesskit");
    assert!(!contains(&neighbor, "outline parent"));
    assert_ne!(outline.record().rgba_hash(), empty.record().rgba_hash());
    assert_ne!(
        outline.record().paint_plan_hash(),
        empty.record().paint_plan_hash()
    );
}

#[test]
fn root_preview_escape_suppresses_hover_until_pointer_leaves() {
    let (ctx, mut root, initial) = setup();
    let anchor = point(&initial, "show outline");
    hover(&ctx, &mut root, anchor, 0.01);
    let (_, opened) = hover(&ctx, &mut root, anchor, 0.5);
    assert!(contains(&opened, "outline parent"));
    frame_at(&ctx, &mut root, vec![key(egui::Key::Escape)], Some(0.6));
    let (_, closed) = hover(&ctx, &mut root, anchor, 1.0);
    assert!(!contains(&closed, "outline parent"));
    hover(&ctx, &mut root, egui::pos2(10.0, 10.0), 1.1);
    hover(&ctx, &mut root, anchor, 1.2);
    let (_, reopened) = hover(&ctx, &mut root, anchor, 1.7);
    assert!(contains(&reopened, "outline parent"));
}

#[test]
fn root_preview_click_closure_and_outside_click_dismiss_panel() {
    let (ctx, mut root, initial) = setup();
    let anchor = point(&initial, "show outline");
    let (_, opened) = activate(&ctx, &mut root, &initial, "show outline", "pointer");
    assert!(contains(&opened, "outline parent"));
    let (_, closed) = activate(&ctx, &mut root, &opened, "show outline", "pointer");
    let (_, suppressed) = hover(&ctx, &mut root, anchor, 1.0);
    assert!(!contains(&suppressed, "outline parent"));
    let (_, opened) = activate(&ctx, &mut root, &closed, "show outline", "accesskit");
    assert!(contains(&opened, "outline parent"));
    let outside = egui::pos2(10.0, 10.0);
    frame(&ctx, &mut root, vec![egui::Event::PointerMoved(outside)]);
    frame(
        &ctx,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let (_, closed) = frame(&ctx, &mut root, vec![]);
    assert!(!contains(&closed, "outline parent"));
}

#[test]
fn root_preview_direct_action_is_forwarded_once_from_each_input_route() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(projection(1, log.clone()))
            .expect("root");
        let ctx = egui::Context::default();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (selected, _) = activate(&ctx, &mut root, &full, "run preview action", mode);
        assert!(log.borrow().is_empty());
        selected
            .forward_events_once(&mut Forwarder)
            .expect("forward");
        assert_eq!(&*log.borrow(), &["preview-action"]);
        assert!(selected.forward_events_once(&mut Forwarder).is_err());
    }
}
