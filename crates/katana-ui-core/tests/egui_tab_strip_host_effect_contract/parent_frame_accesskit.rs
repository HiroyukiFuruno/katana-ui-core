use super::*;

pub(super) fn parent_enabled_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    enabled: bool,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    let mut output = context.run_ui(input(events), |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            root.show(ui).unwrap();
        });
    });
    output.textures_delta.clear();
    output
}

pub(super) fn clipped_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) {
    let mut output = context.run_ui(input(events), |ui| {
        ui.set_clip_rect(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            CLIPPED_VIEWPORT_SIZE,
        ));
        root.show(ui).unwrap();
    });
    output.textures_delta.clear();
}

pub(super) fn accesskit_click(
    output: &egui::FullOutput,
    label: &str,
) -> Result<egui::Event, String> {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "missing AccessKit update".to_owned())?;
    let (id, _) = update
        .nodes
        .iter()
        .find(|(_, node)| {
            node.label() == Some(label) && node.role() == egui::accesskit::Role::Button
        })
        .ok_or_else(|| format!("missing AccessKit button {label}"))?;
    Ok(egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_tree: egui::accesskit::TreeId::ROOT,
            action: egui::accesskit::Action::Click,
            target_node: *id,
            data: None,
        },
    ))
}

#[test]
fn disabled_parent_rejects_tab_strip_accesskit_until_reenabled() -> Result<(), String> {
    let tab_a = TabStripTabTarget::from_opaque_bytes(b"parent-disabled-ax-a");
    let tab_b = TabStripTabTarget::from_opaque_bytes(b"parent-disabled-ax-b");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            tab_a,
            tab_b,
            TabStripGroupTarget::from_opaque_bytes(b"parent-disabled-ax"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let disabled = parent_enabled_frame(&context, &mut root, false, Vec::new());
    let disabled_click = accesskit_click(&disabled, "同じ名前")?;

    let _ = parent_enabled_frame(&context, &mut root, false, vec![disabled_click]);
    if host.lock().map_err(|error| error.to_string())?.operations != 0 {
        return Err("a disabled parent forwarded a tab AccessKit action".to_owned());
    }
    let enabled = parent_enabled_frame(&context, &mut root, true, Vec::new());
    let _ = parent_enabled_frame(
        &context,
        &mut root,
        true,
        vec![accesskit_click(&enabled, "同じ名前")?],
    );
    if host.lock().map_err(|error| error.to_string())?.operations != 1 {
        return Err("the reenabled parent did not forward exactly one tab action".to_owned());
    }
    Ok(())
}

#[test]
fn disabled_parent_discards_tab_strip_pointer_capture() -> Result<(), String> {
    let tab_a = TabStripTabTarget::from_opaque_bytes(b"parent-disabled-pointer-a");
    let tab_b = TabStripTabTarget::from_opaque_bytes(b"parent-disabled-pointer-b");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            tab_a,
            tab_b,
            TabStripGroupTarget::from_opaque_bytes(b"parent-disabled-pointer"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let point = button_bounds(&frame(&context, &mut root, Vec::new()), "同じ名前").center();

    let _ = parent_enabled_frame(
        &context,
        &mut root,
        false,
        vec![primary_button(point, true)],
    );
    let _ = parent_enabled_frame(
        &context,
        &mut root,
        true,
        vec![primary_button(point, false)],
    );
    if host.lock().map_err(|error| error.to_string())?.operations != 0 {
        return Err("a disabled parent retained a tab pointer capture".to_owned());
    }
    let _ = parent_enabled_frame(&context, &mut root, true, vec![primary_button(point, true)]);
    let _ = parent_enabled_frame(
        &context,
        &mut root,
        true,
        vec![primary_button(point, false)],
    );
    if host.lock().map_err(|error| error.to_string())?.operations != 1 {
        return Err(
            "a reenabled parent did not dispatch exactly one tab pointer action".to_owned(),
        );
    }
    Ok(())
}

pub(super) fn primary_button(point: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: point,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn primary_gesture(point: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(point),
        primary_button(point, pressed),
    ]
}
