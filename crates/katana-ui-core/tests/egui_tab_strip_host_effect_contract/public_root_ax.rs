use super::*;

#[test]
fn public_root_rename_editor_closes_when_lease_revokes_rename_contract() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"rename-revoked");
    for (revision, renamable, with_placeholder) in [(2, false, true), (3, true, false)] {
        let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
        let mut root = root_with_host(
            projection_with_popup(1, group.clone(), false, true),
            Arc::clone(&host),
        );
        let context = egui::Context::default();
        context.enable_accesskit();
        let initial = frame(&context, &mut root, Vec::new());
        assert!(button_bounds(&initial, "グループ名").is_positive());
        frame(&context, &mut root, Vec::new());
        frame(
            &context,
            &mut root,
            vec![egui::Event::Text("draft".to_owned())],
        );

        let popup = if with_placeholder {
            TabStripGroupPopupPresentation::new().rename_placeholder(TabStripText::new("Rename"))
        } else {
            TabStripGroupPopupPresentation::new()
        };
        let revoked = TabStripProjection::new(
            revision,
            TabStripCorrelation::from_opaque_bytes(b"rename-revoked"),
        )
        .group(
            TabStripGroupDescriptor::new(group.clone(), TabStripText::new("グループ"))
                .capabilities(TabStripGroupCapabilities::new().renamable(renamable))
                .popup(popup),
        );
        root.synchronize_with_lease(lease_for(revision, revoked, HostPort(Arc::clone(&host))))
            .unwrap();

        let mut result = None;
        let mut output = context.run_ui(
            input(vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]),
            |ui| result = Some(root.show(ui)),
        );
        output.textures_delta.clear();
        let failure = result
            .expect("root show result")
            .err()
            .map(|error| error.to_string());
        assert!(
            failure.is_none(),
            "root render failed after rename revocation: {failure:?}"
        );
        assert!(host.lock().unwrap().renamed_groups.is_empty());
    }
}

pub(super) fn rightmost_ax_button_id(
    output: &egui::FullOutput,
    label: &str,
) -> egui::accesskit::NodeId {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == egui::accesskit::Role::Button && node.label() == Some(label)
        })
        .max_by(|(_, left), (_, right)| {
            left.bounds()
                .expect("left bounds")
                .x0
                .total_cmp(&right.bounds().expect("right bounds").x0)
        })
        .map(|(id, _)| *id)
        .expect("rightmost AX button")
}

pub(super) fn ax_activate(target_node: egui::accesskit::NodeId) -> Vec<egui::Event> {
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_tree: egui::accesskit::TreeId::ROOT,
            action: egui::accesskit::Action::Click,
            target_node,
            data: None,
        },
    )]
}

#[test]
fn public_root_accesskit_opens_operationless_japanese_submenu_without_host_effect() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"ax-submenu-group");
    let popup = TabStripGroupPopupPresentation::new().entry(
        TabStripMenuEntry::submenu(TabStripText::new("親⭐️"), TabStripText::new("親⭐️")).child(
            TabStripMenuEntry::action(
                TabStripText::new("子"),
                TabStripText::new("子"),
                TabStripMenuOperation::CloseGroup,
            ),
        ),
    );
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"ax-submenu-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(group.clone(), TabStripText::new("親グループ"))
            .capabilities(
                TabStripGroupCapabilities::new()
                    .menu_available(true)
                    .closeable(true),
            )
            .popup(popup),
    );
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(projection, Arc::clone(&host));
    let context = egui::Context::default();
    context.enable_accesskit();
    let group_bounds = button_bounds(&frame(&context, &mut root, Vec::new()), "親グループ");
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: group_bounds.center(),
            button: egui::PointerButton::Secondary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: group_bounds.center(),
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let parent_frame = frame(&context, &mut root, Vec::new());
    assert!(button_bounds(&parent_frame, "親⭐️").is_positive());
    let parent = ax_button_id(&parent_frame, "親⭐️");
    frame(&context, &mut root, ax_activate(parent));
    assert_eq!(0, host.lock().unwrap().operations);
    let child_frame = frame(&context, &mut root, Vec::new());
    let child = ax_button_id(&child_frame, "子");
    frame(&context, &mut root, ax_activate(child));
    assert_eq!(host.lock().unwrap().closed_groups, vec![group]);
    assert_eq!(1, host.lock().unwrap().operations);
}
