use super::*;

fn activate_nested_context(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    opened: &super::super::SanitizedDocumentRootFrame,
) -> super::super::SanitizedDocumentRootFrame {
    let item = opened
        .output
        .context_menu_record
        .as_ref()
        .expect("opened context menu record")
        .items
        .first()
        .expect("submenu item bounds");
    let p = egui::pos2(
        item.bounds.x as f32 + item.bounds.width as f32 / 2.0,
        item.bounds.y as f32 + item.bounds.height as f32 / 2.0,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(p)]);
    let _ = run_root_frame_events(context, root, vec![pointer_button(p, true)]);
    let (_, submenu) = run_root_frame_events(context, root, vec![pointer_button(p, false)]);
    let child = submenu
        .output
        .context_menu_record
        .as_ref()
        .expect("submenu context menu record")
        .items
        .first()
        .expect("submenu leaf bounds");
    let cp = egui::pos2(
        child.bounds.x as f32 + child.bounds.width as f32 / 2.0,
        child.bounds.y as f32 + child.bounds.height as f32 / 2.0,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(cp)]);
    let _ = run_root_frame_events(context, root, vec![pointer_button(cp, true)]);
    run_root_frame_events(context, root, vec![pointer_button(cp, false)]).1
}

fn activate_context_keyboard(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
) -> super::super::SanitizedDocumentRootFrame {
    let _ = run_root_frame_events(context, root, vec![key_press(egui::Key::ArrowDown)]);
    run_root_frame_events(context, root, vec![key_press(egui::Key::Enter)]).1
}

fn activate_context_accesskit(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    opened_output: &egui::FullOutput,
) -> super::super::SanitizedDocumentRootFrame {
    let node = context_menu_node(opened_output, "葉 日本語 ⭐️👩‍💻").0;
    run_root_frame_events(
        context,
        root,
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: node,
                data: None,
            },
        )],
    )
    .1
}

fn activate_context_pointer(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    opened: &super::super::SanitizedDocumentRootFrame,
) -> super::super::SanitizedDocumentRootFrame {
    let item = opened
        .output
        .context_menu_record
        .as_ref()
        .expect("opened context menu record")
        .items
        .first()
        .expect("leaf item bounds");
    let p = egui::pos2(
        item.bounds.x as f32 + item.bounds.width as f32 / 2.0,
        item.bounds.y as f32 + item.bounds.height as f32 / 2.0,
    );
    let _ = run_root_frame_events(context, root, vec![egui::Event::PointerMoved(p)]);
    let _ = run_root_frame_events(context, root, vec![pointer_button(p, true)]);
    run_root_frame_events(context, root, vec![pointer_button(p, false)]).1
}

pub(super) fn activate_context_route(
    context: &egui::Context,
    root: &mut super::super::SanitizedDocumentRoot,
    opened_output: &egui::FullOutput,
    opened: &super::super::SanitizedDocumentRootFrame,
    route: &str,
) -> super::super::SanitizedDocumentRootFrame {
    match route {
        "nested" => activate_nested_context(context, root, opened),
        "keyboard" => activate_context_keyboard(context, root),
        "accesskit" => activate_context_accesskit(context, root, opened_output),
        _ => activate_context_pointer(context, root, opened),
    }
}
