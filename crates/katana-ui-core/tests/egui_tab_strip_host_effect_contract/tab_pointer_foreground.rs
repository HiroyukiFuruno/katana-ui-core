use super::*;

pub(super) fn foreground_frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
    point: egui::Pos2,
) {
    let mut output = context.run_ui(input(events), |ui| {
        root.show(ui).unwrap();
        let _ = egui::Area::new(foreground_layer_id().id)
            .order(egui::Order::Foreground)
            .fixed_pos(point - FOREGROUND_POINTER_OFFSET)
            .show(ui.ctx(), |ui| {
                let _ = ui.allocate_exact_size(FOREGROUND_POINTER_SIZE, egui::Sense::click());
            });
    });
    output.textures_delta.clear();
}

pub(super) fn foreground_layer_id() -> egui::LayerId {
    egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("tab-strip-foreground-pointer-owner"),
    )
}

pub(super) fn visible_tab_pointer_dispatches_once(identity: &[u8]) -> Result<(), String> {
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            TabStripTabTarget::from_opaque_bytes([identity, b"-a"].concat()),
            TabStripTabTarget::from_opaque_bytes([identity, b"-b"].concat()),
            TabStripGroupTarget::from_opaque_bytes([identity, b"-group"].concat()),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let point = button_bounds(&frame(&context, &mut root, Vec::new()), "同じ名前").center();
    frame(&context, &mut root, primary_gesture(point, true));
    frame(&context, &mut root, primary_gesture(point, false));
    (host.lock().map_err(|error| error.to_string())?.operations == 1)
        .then_some(())
        .ok_or_else(|| "a visible tab response did not dispatch exactly once".to_owned())
}

#[test]
fn clipped_pointer_cannot_activate_a_tab_strip_response() -> Result<(), String> {
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            TabStripTabTarget::from_opaque_bytes(b"clipped-pointer-a"),
            TabStripTabTarget::from_opaque_bytes(b"clipped-pointer-b"),
            TabStripGroupTarget::from_opaque_bytes(b"clipped-pointer"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let point = button_bounds(&frame(&context, &mut root, Vec::new()), "同じ名前").center();

    clipped_frame(&context, &mut root, primary_gesture(point, true));
    clipped_frame(&context, &mut root, primary_gesture(point, false));
    if host.lock().map_err(|error| error.to_string())?.operations != 0 {
        return Err("a clipped tab response accepted a pointer capture".to_owned());
    }
    visible_tab_pointer_dispatches_once(b"clipped-visible")
}

#[test]
fn foreground_owned_pointer_cannot_activate_a_tab_strip_response() -> Result<(), String> {
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            TabStripTabTarget::from_opaque_bytes(b"foreground-pointer-a"),
            TabStripTabTarget::from_opaque_bytes(b"foreground-pointer-b"),
            TabStripGroupTarget::from_opaque_bytes(b"foreground-pointer"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let point = button_bounds(&frame(&context, &mut root, Vec::new()), "同じ名前").center();
    foreground_frame(&context, &mut root, Vec::new(), point);
    foreground_frame(&context, &mut root, Vec::new(), point);
    if context.layer_id_at(point) != Some(foreground_layer_id()) {
        return Err("the foreground control did not own the pointer coordinate".to_owned());
    }
    foreground_frame(&context, &mut root, primary_gesture(point, true), point);
    foreground_frame(&context, &mut root, primary_gesture(point, false), point);
    if host.lock().map_err(|error| error.to_string())?.operations != 0 {
        return Err("a foreground-owned pointer activated a tab response".to_owned());
    }
    visible_tab_pointer_dispatches_once(b"foreground-visible")
}

#[test]
fn outside_primary_release_clears_a_tab_strip_pointer_capture() -> Result<(), String> {
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(
            1,
            TabStripTabTarget::from_opaque_bytes(b"outside-release-a"),
            TabStripTabTarget::from_opaque_bytes(b"outside-release-b"),
            TabStripGroupTarget::from_opaque_bytes(b"outside-release"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let point = button_bounds(&frame(&context, &mut root, Vec::new()), "同じ名前").center();
    frame(&context, &mut root, primary_gesture(point, true));
    foreground_frame(&context, &mut root, Vec::new(), point);
    foreground_frame(&context, &mut root, Vec::new(), point);
    if context.layer_id_at(point) != Some(foreground_layer_id()) {
        return Err("the foreground control did not own the pointer coordinate".to_owned());
    }
    foreground_frame(&context, &mut root, primary_gesture(point, false), point);
    frame(&context, &mut root, primary_gesture(point, false));
    (host.lock().map_err(|error| error.to_string())?.operations == 0)
        .then_some(())
        .ok_or_else(|| "an outside release left a tab pointer capture behind".to_owned())
}

#[test]
fn public_root_removed_tab_drag_clears_before_release_and_allows_next_drag() {
    assert_invalid_tab_drag_clears_and_allows_next_drag(false);
    assert_invalid_tab_drag_clears_and_allows_next_drag(true);
}

pub(super) fn ax_button_id(output: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find_map(|(id, node)| {
            (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                .then_some(*id)
        })
        .unwrap_or_else(|| panic!("AX button missing: {label}"))
}
