use super::*;

pub(super) fn frame(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    context.enable_accesskit();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            root.show(ui).unwrap();
        },
    );
    output.textures_delta.clear();
    output
}

pub(super) fn click(output: &egui::FullOutput, label: &str) -> egui::Event {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("AX update");
    let (id, node) = update
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Button && node.label() == Some(label))
        .expect(label);
    let _ = node;
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        target_tree: egui::accesskit::TreeId::ROOT,
        action: egui::accesskit::Action::Click,
        target_node: *id,
        data: None,
    })
}

pub(super) fn projection() -> TabStripProjection {
    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"tab"),
        TabStripText::new("Tab"),
    )
    .capabilities(
        TabStripTabCapabilities::new()
            .selectable(true)
            .closeable(true),
    )
    .trailing_control(TabStripControlPresentation::new(
        TabStripText::new("Close tab"),
        TabStripText::new("Close tab"),
    ))
    .context_menu(
        TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
            TabStripText::new("Context close"),
            TabStripText::new("Context close"),
            TabStripMenuOperation::RequestClose,
        )),
    );
    TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"correlation"))
        .tab(tab)
        .capabilities(
            TabStripSurfaceCapabilities::new()
                .previous_available(true)
                .next_available(true),
        )
        .navigation(TabStripNavigationPresentation::new(
            TabStripControlPresentation::new(
                TabStripText::new("Previous"),
                TabStripText::new("Previous"),
            ),
            TabStripControlPresentation::new(TabStripText::new("Next"), TabStripText::new("Next")),
        ))
}

#[test]
fn secondary_click_outside_dismisses_an_open_tab_menu() {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let lease = TabStripProjectionLease::new(projection())
        .with_proposal_port(RecordingPort(Arc::clone(&recorded)));
    let mut root = EguiTextCommandSurfaceRootFactory::new().retain_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(token(), |_| Ok(None))
            .with_tab_strip(lease),
    ).unwrap();
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let tab_bounds = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.role() == Role::Button && node.label() == Some("Tab"))
                .then(|| node.bounds())
                .flatten()
        })
        .unwrap();
    let tab = egui::pos2(
        (tab_bounds.x0 + tab_bounds.x1) as f32 / 2.0,
        (tab_bounds.y0 + tab_bounds.y1) as f32 / 2.0,
    );
    let opened = frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(tab),
            egui::Event::PointerButton {
                pos: tab,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: tab,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let menu_click = click(&opened, "Context close");
    let outside = egui::pos2(500.0, 500.0);
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(outside),
            egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(&context, &mut root, vec![menu_click]);
    assert!(
        recorded.lock().unwrap().is_empty(),
        "dismissed menu must not accept its old action"
    );
}
