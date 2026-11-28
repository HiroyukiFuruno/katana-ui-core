use super::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
    input_actions::{key, node},
    navigation_contract::{Forwarder, frame, lease},
    preview_controls_contract::projection,
};
use std::{cell::RefCell, rc::Rc};

const VIEWPORT_SIZE: egui::Vec2 = egui::vec2(900.0, 600.0);
const FOCUS_TRAVERSAL_LIMIT: usize = 40;

#[test]
fn discarded_keyboard_navigation_replays_preview_breadcrumb_and_outline_once() {
    replay_preview_navigation();
    replay_breadcrumb_navigation();
    replay_outline_navigation();
}

#[test]
fn replayed_navigation_submission_rejects_an_expired_projection_lease() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1, log.clone()))
        .expect("root");
    let context = egui::Context::default();
    let (_, full) = frame(&context, &mut root, Vec::new());
    let frame = focus_then_discard_enter(&context, &mut root, &full, "run preview action");
    root.synchronize_with_lease(projection(2, log.clone()))
        .expect("replace projection");
    assert!(frame.forward_events_once(&mut Forwarder).is_err());
    assert!(log.borrow().is_empty());
}

fn replay_preview_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1, log.clone()))
        .expect("root");
    let context = egui::Context::default();
    let (_, full) = frame(&context, &mut root, Vec::new());
    let frame = focus_then_discard_enter(&context, &mut root, &full, "run preview action");
    forward_once(&frame, &log, "preview-action");
}

fn replay_breadcrumb_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, log.clone()))
        .expect("root");
    let context = egui::Context::default();
    let (_, full) = frame(&context, &mut root, Vec::new());
    let (_, full) = activate_accesskit(&context, &mut root, &full, "parent crumb");
    let (_, full) = activate_accesskit(&context, &mut root, &full, "nested menu");
    let frame = focus_then_discard_enter(&context, &mut root, &full, "select opaque leaf");
    forward_once(&frame, &log, "opaque-target");
}

fn replay_outline_navigation() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(projection(1, log.clone()))
        .expect("root");
    let context = egui::Context::default();
    let (_, full) = frame(&context, &mut root, Vec::new());
    let (_, full) = activate_accesskit(&context, &mut root, &full, "show outline");
    let (_, _) = activate_accesskit(&context, &mut root, &full, "outline parent");
    let (_, full) = frame(&context, &mut root, Vec::new());
    let frame = focus_then_discard_enter(&context, &mut root, &full, "outline leaf");
    forward_once(&frame, &log, "opaque-leaf");
}

fn activate_accesskit(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
) -> (super::EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    let (id, _) = node(full, label);
    frame(
        context,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_node: id,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    )
}

fn focus_then_discard_enter(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
) -> super::EguiTextCommandSurfaceHostRootFrame {
    let (id, _) = node(full, label);
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if focused(context, id) {
            break;
        }
        frame(context, root, vec![key(egui::Key::Tab)]);
    }
    assert!(focused(context, id));
    discarded_frame(context, root, vec![key(egui::Key::Enter)])
}

fn focused(context: &egui::Context, id: egui::accesskit::NodeId) -> bool {
    context.memory(|memory| {
        memory
            .focused()
            .is_some_and(|focused| focused.accesskit_id() == id)
    })
}

fn discarded_frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> super::EguiTextCommandSurfaceHostRootFrame {
    let mut frame = None;
    let mut pass = 0;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT_SIZE)),
            events,
            ..Default::default()
        },
        |ui| {
            frame = Some(root.show(ui).expect("root frame"));
            if pass == 0 {
                ui.ctx().request_discard("replay keyboard navigation");
            }
            pass += 1;
        },
    );
    output.textures_delta.clear();
    assert_eq!(pass, 2);
    frame.expect("final frame")
}

fn forward_once(
    frame: &super::EguiTextCommandSurfaceHostRootFrame,
    log: &Rc<RefCell<Vec<String>>>,
    target: &str,
) {
    frame.forward_events_once(&mut Forwarder).expect("forward");
    assert_eq!(&*log.borrow(), &[target]);
    assert!(frame.forward_events_once(&mut Forwarder).is_err());
}
