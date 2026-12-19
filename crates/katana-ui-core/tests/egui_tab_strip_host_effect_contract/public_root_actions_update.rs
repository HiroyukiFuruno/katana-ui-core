use super::*;

#[test]
fn public_root_actions_update_host_state_for_distinct_opaque_same_label_tabs() {
    let tab_a = TabStripTabTarget::from_opaque_bytes(b"tab-a");
    let tab_b = TabStripTabTarget::from_opaque_bytes(b"tab-b");
    let group = TabStripGroupTarget::from_opaque_bytes(b"group");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection(1, tab_a.clone(), tab_b.clone(), group),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let same_label_nodes = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.label() == Some("同じ名前") && node.role() == egui::accesskit::Role::Button
        })
        .count();
    assert_eq!(same_label_nodes, 2);

    let target = button_bounds(&initial, "同じ名前");
    let point = target.center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    let state = host.lock().unwrap();
    assert!(state.selected == Some(tab_a) || state.selected == Some(tab_b));
    assert_eq!(state.operations, 1);
}

#[test]
fn public_root_close_control_updates_host_state_for_the_second_same_label_tab() {
    let tab_a = TabStripTabTarget::from_opaque_bytes(b"tab-a-close");
    let tab_b = TabStripTabTarget::from_opaque_bytes(b"tab-b-close");
    let group = TabStripGroupTarget::from_opaque_bytes(b"group-close");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    host.lock().unwrap().tab_order = vec![
        TabStripTabTarget::from_opaque_bytes(b"tab-a-close"),
        tab_b.clone(),
    ];
    let mut root = root_with_host(
        projection(1, tab_a, tab_b.clone(), group),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let close_buttons = button_bounds_all(&initial, "閉じる");
    assert_eq!(close_buttons.len(), 2);
    let point = close_buttons[1].center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    let state = host.lock().unwrap();
    assert_eq!(state.closed, vec![tab_b]);
    assert_eq!(
        state.tab_order,
        vec![TabStripTabTarget::from_opaque_bytes(b"tab-a-close")]
    );
    assert_eq!(state.operations, 1);
}

#[test]
fn public_root_menu_pin_group_and_remove_actions_update_host_state_stepwise() {
    let tab = TabStripTabTarget::from_opaque_bytes(b"menu-tab");
    let group = TabStripGroupTarget::from_opaque_bytes(b"menu-group");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection_with_group_menu(1, tab.clone(), group.clone()),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let tab_bounds = button_bounds(&initial, "Menu target");

    click_menu_action(&context, &mut root, tab_bounds, "Pin");
    assert_eq!(host.lock().unwrap().pinned, vec![tab.clone()]);
    click_menu_action(&context, &mut root, tab_bounds, "Unpin");
    assert!(host.lock().unwrap().pinned.is_empty());
    click_menu_action(&context, &mut root, tab_bounds, "Create group");
    assert_eq!(host.lock().unwrap().created_groups, vec![tab.clone()]);
    click_menu_action(&context, &mut root, tab_bounds, "Move to group");
    assert_eq!(
        host.lock().unwrap().moved_tabs,
        vec![(tab.clone(), group.clone())]
    );
    assert_eq!(
        host.lock().unwrap().group_membership,
        vec![(tab.clone(), group.clone())]
    );
    click_menu_action(&context, &mut root, tab_bounds, "Remove from group");
    assert_eq!(host.lock().unwrap().removed_tabs, vec![tab]);
    assert!(host.lock().unwrap().group_membership.is_empty());
}
