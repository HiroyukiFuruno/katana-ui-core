use super::input_actions::{activate, key, node};
use super::navigation_contract::{Forwarder, frame, lease};
use super::*;
use std::{cell::RefCell, rc::Rc};

#[test]
fn breadcrumb_leaf_dispatches_once_for_pointer_keyboard_and_accesskit() {
    for mode in ["pointer", "keyboard", "accesskit"] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, log.clone()))
            .expect("root");
        let ctx = egui::Context::default();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (selected, _) = activate(&ctx, &mut root, &full, "direct crumb", mode);
        assert!(log.borrow().is_empty());
        selected
            .forward_events_once(&mut Forwarder)
            .expect("deliver");
        assert_eq!(&*log.borrow(), &["opaque-direct"], "{mode}");
        assert!(selected.forward_events_once(&mut Forwarder).is_err());
        let (redraw, _) = frame(&ctx, &mut root, vec![]);
        redraw.forward_events_once(&mut Forwarder).expect("redraw");
        assert_eq!(log.borrow().len(), 1, "{mode}");
    }
}

#[test]
fn breadcrumb_passive_segments_and_dismissal_do_not_dispatch() {
    for dismissal in ["escape", "outside"] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease(1, log.clone()))
            .expect("root");
        let ctx = egui::Context::default();
        let (_, full) = frame(&ctx, &mut root, vec![]);
        let (passive, full) = activate(&ctx, &mut root, &full, "passive crumb", "accesskit");
        passive
            .forward_events_once(&mut Forwarder)
            .expect("passive frame");
        assert!(log.borrow().is_empty());
        let (_, full) = activate(&ctx, &mut root, &full, "parent crumb", "accesskit");
        node(&full, "nested menu");
        let events = dismissal_input(dismissal);
        let (closed, _) = frame(&ctx, &mut root, events);
        closed
            .forward_events_once(&mut Forwarder)
            .expect("close frame");
        let (_, full) = frame(&ctx, &mut root, vec![]);
        assert!(!has_label(&full, "nested menu"));
        assert!(log.borrow().is_empty());
    }
}

const OUTSIDE_POINT: egui::Pos2 = egui::pos2(850.0, 550.0);

fn dismissal_input(mode: &str) -> Vec<egui::Event> {
    if mode == "escape" {
        return vec![key(egui::Key::Escape)];
    }
    let point = OUTSIDE_POINT;
    vec![
        egui::Event::PointerMoved(point),
        egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn has_label(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .expect("AX")
        .nodes
        .iter()
        .any(|(_, node)| node.label() == Some(label))
}

#[test]
fn breadcrumb_reprojection_rejects_previous_raw_accesskit_target() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, log.clone()))
        .expect("root");
    let ctx = egui::Context::default();
    let (_, full) = frame(&ctx, &mut root, vec![]);
    let (old_id, _) = node(&full, "direct crumb");
    root.synchronize_with_lease(lease(2, log.clone()))
        .expect("replace");
    let (stale, _) = frame(
        &ctx,
        &mut root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_node: old_id,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    );
    stale
        .forward_events_once(&mut Forwarder)
        .expect("no stale submission");
    assert!(log.borrow().is_empty());
}
