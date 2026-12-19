use super::*;

pub(super) fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("current preview control node")
}

pub(super) fn node_center(full: &egui::FullOutput, label: &str) -> egui::Pos2 {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.label() == Some(label)).then(|| {
                    node.bounds().map(|bounds| {
                        egui::pos2(
                            (bounds.x0 + bounds.x1) as f32 / 2.0,
                            (bounds.y0 + bounds.y1) as f32 / 2.0,
                        )
                    })
                })
            })
        })
        .flatten()
        .expect("current preview control bounds")
}

pub(super) fn enter() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn has_label(full: &egui::FullOutput, label: &str) -> bool {
    full.platform_output
        .accesskit_update
        .as_ref()
        .is_some_and(|update| {
            update
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        })
}

pub(super) fn focus_then_discard_enter(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    focus_then_discard(context, root, id, vec![enter()])
}

pub(super) fn focus_then_discard(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
    events: Vec<egui::Event>,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame {
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if context.memory(|memory| {
            memory
                .focused()
                .is_some_and(|focused| focused.accesskit_id() == id)
        }) {
            break;
        }
        frame(
            context,
            root,
            true,
            vec![egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    assert!(context.memory(|memory| {
        memory
            .focused()
            .is_some_and(|focused| focused.accesskit_id() == id)
    }));
    discarded_frame(context, root, events)
}

#[test]
fn discarded_keyboard_preview_and_outline_navigation_forward_once() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut preview_root = root(Rc::clone(&log));
    let context = egui::Context::default();
    let (_, initial) = frame(&context, &mut preview_root, true, Vec::new());
    let selected = focus_then_discard_enter(
        &context,
        &mut preview_root,
        node(&initial, "run preview action"),
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed preview");
    assert_eq!(&*log.borrow(), &["run-target"]);
    assert!(selected.forward_events_once(&mut Forwarder).is_err());

    let log = Rc::new(RefCell::new(Vec::new()));
    let mut outline_root = root(Rc::clone(&log));
    let (_, initial) = frame(&context, &mut outline_root, true, Vec::new());
    let (opened, opened_full) = frame(
        &context,
        &mut outline_root,
        true,
        vec![click(node(&initial, "show outline"))],
    );
    opened
        .forward_events_once(&mut Forwarder)
        .expect("open outline");
    let (expanded, _) = frame(
        &context,
        &mut outline_root,
        true,
        vec![click(node(&opened_full, "outline parent"))],
    );
    expanded
        .forward_events_once(&mut Forwarder)
        .expect("expand outline");
    let (_, leaf_full) = frame(&context, &mut outline_root, true, Vec::new());
    let selected = focus_then_discard_enter(
        &context,
        &mut outline_root,
        node(&leaf_full, "outline leaf"),
    );
    selected
        .forward_events_once(&mut Forwarder)
        .expect("replayed outline");
    assert_eq!(&*log.borrow(), &["leaf-target"]);
}
