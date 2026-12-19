use super::*;

#[test]
fn public_root_operationless_submenus_reject_disabled_stale_and_removed_targets() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"ax-submenu-matrix-group");
    let popup = TabStripGroupPopupPresentation::new()
        .entry(TabStripMenuEntry::submenu(
            TabStripText::new("空"),
            TabStripText::new("空"),
        ))
        .entry(
            TabStripMenuEntry::submenu(TabStripText::new("無効"), TabStripText::new("無効"))
                .enabled(false)
                .child(TabStripMenuEntry::action(
                    TabStripText::new("無効の子"),
                    TabStripText::new("無効の子"),
                    TabStripMenuOperation::CloseGroup,
                )),
        )
        .entry(
            TabStripMenuEntry::submenu(TabStripText::new("同じ⭐️"), TabStripText::new("同じ⭐️"))
                .child(
                    TabStripMenuEntry::submenu(
                        TabStripText::new("同じ⭐️"),
                        TabStripText::new("同じ⭐️"),
                    )
                    .child(TabStripMenuEntry::action(
                        TabStripText::new("同じ⭐️"),
                        TabStripText::new("同じ⭐️"),
                        TabStripMenuOperation::CloseGroup,
                    )),
                ),
        );
    let projection = TabStripProjection::new(
        1,
        TabStripCorrelation::from_opaque_bytes(b"ax-submenu-matrix-correlation"),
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
    let root_menu = frame(&context, &mut root, Vec::new());
    assert!(
        !root_menu
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| {
                node.role() == egui::accesskit::Role::Button && node.label() == Some("空")
            }),
        "an empty operationless row must not publish an actionable AX button"
    );
    assert_eq!(
        host.lock().unwrap().operations,
        0,
        "empty parent is local only"
    );

    let disabled = button_bounds(&root_menu, "無効").center();
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: disabled,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let disabled_release = frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: disabled,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(
        !disabled_release
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, node)| node.label() == Some("無効の子")),
        "a disabled submenu parent must not expose its child after pointer activation"
    );
    assert_eq!(
        host.lock().unwrap().operations,
        0,
        "disabled parent is inert"
    );

    let parent = rightmost_ax_button_id(&root_menu, "同じ⭐️");
    assert_eq!(
        root_menu
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(id, _)| *id == parent)
            .unwrap()
            .1
            .is_expanded(),
        Some(false)
    );
    frame(&context, &mut root, ax_activate(parent));
    assert_eq!(
        host.lock().unwrap().operations,
        0,
        "parent does not emit an operation"
    );
    let nested = frame(&context, &mut root, Vec::new());
    assert_eq!(
        nested
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(id, _)| *id == parent)
            .unwrap()
            .1
            .is_expanded(),
        Some(true)
    );
    let child_parent = rightmost_ax_button_id(&nested, "同じ⭐️");
    frame(&context, &mut root, ax_activate(child_parent));
    assert_eq!(
        host.lock().unwrap().operations,
        0,
        "nested parent does not emit an operation"
    );
    let leaf_frame = frame(&context, &mut root, Vec::new());
    let leaf = rightmost_ax_button_id(&leaf_frame, "同じ⭐️");
    frame(&context, &mut root, ax_activate(leaf));
    assert_eq!(host.lock().unwrap().closed_groups, vec![group.clone()]);
    assert_eq!(
        host.lock().unwrap().operations,
        1,
        "child is delivered exactly once"
    );

    root.synchronize_with_lease(lease_for(
        2,
        TabStripProjection::new(
            2,
            TabStripCorrelation::from_opaque_bytes(b"replacement-correlation"),
        ),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, ax_activate(leaf));
    assert_eq!(
        host.lock().unwrap().operations,
        1,
        "removed stale leaf is rejected"
    );
}
