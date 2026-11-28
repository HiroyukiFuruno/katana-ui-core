use super::navigation_contract::frame;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
};
const FOCUS_TRAVERSAL_LIMIT: usize = 40;

pub(super) fn node(
    full: &egui::FullOutput,
    label: &str,
) -> (egui::accesskit::NodeId, egui::accesskit::Rect) {
    let (id, node) = full
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX")
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label) || node.value() == Some(label))
        .expect(label);
    (*id, node.bounds().expect("bounds"))
}

pub(super) fn activate(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    full: &egui::FullOutput,
    label: &str,
    mode: &str,
) -> (EguiTextCommandSurfaceHostRootFrame, egui::FullOutput) {
    let (id, bounds) = node(full, label);
    let events = match mode {
        "pointer" => pointer_click(ctx, root, bounds),
        "keyboard" => keyboard_activation(ctx, root, id),
        _ => vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_node: id,
                target_tree: egui::accesskit::TreeId::ROOT,
                data: None,
            },
        )],
    };
    frame(ctx, root, events)
}

fn pointer_click(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    bounds: egui::accesskit::Rect,
) -> Vec<egui::Event> {
    let point = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    frame(ctx, root, vec![egui::Event::PointerMoved(point)]);
    [true, false]
        .map(|pressed| egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        })
        .to_vec()
}

fn keyboard_activation(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    id: egui::accesskit::NodeId,
) -> Vec<egui::Event> {
    for _ in 0..FOCUS_TRAVERSAL_LIMIT {
        if ctx.memory(|memory| {
            memory
                .focused()
                .is_some_and(|focused| focused.accesskit_id() == id)
        }) {
            break;
        }
        frame(ctx, root, vec![key(egui::Key::Tab)]);
    }
    assert!(ctx.memory(|memory| {
        memory
            .focused()
            .is_some_and(|focused| focused.accesskit_id() == id)
    }));
    vec![key(egui::Key::Enter)]
}

pub(super) fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
