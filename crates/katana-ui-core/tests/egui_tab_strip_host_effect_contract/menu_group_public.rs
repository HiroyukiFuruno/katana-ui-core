use super::*;

pub(super) fn click_menu_action(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    tab_bounds: egui::Rect,
    action_label: &str,
) {
    let point = tab_bounds.center();
    frame(
        context,
        root,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    frame(
        context,
        root,
        vec![egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    let menu = frame(context, root, Vec::new());
    let action = button_bounds(&menu, action_label).center();
    frame(
        context,
        root,
        vec![
            egui::Event::PointerMoved(action),
            egui::Event::PointerButton {
                pos: action,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: action,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
}

#[test]
fn public_root_ungroup_menu_removes_real_group_membership() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"ungroup-group");
    let member = TabStripTabTarget::from_opaque_bytes(b"ungroup-member");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    host.lock().unwrap().group_order.push(group.clone());
    host.lock()
        .unwrap()
        .group_membership
        .push((member, group.clone()));
    let mut root = root_with_host(
        projection_with_group_actions(
            1,
            group.clone(),
            TabStripTabTarget::from_opaque_bytes(b"unused"),
        ),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    click_menu_action(
        &context,
        &mut root,
        button_bounds(&initial, "操作グループ"),
        "Ungroup",
    );
    let state = host.lock().unwrap();
    assert_eq!(state.ungrouped, vec![group]);
    assert!(state.group_membership.is_empty());
}

#[test]
fn public_root_close_group_menu_closes_real_member_tab() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"close-group");
    let member = TabStripTabTarget::from_opaque_bytes(b"close-member");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    host.lock().unwrap().group_order.push(group.clone());
    host.lock().unwrap().tab_order = vec![
        member.clone(),
        TabStripTabTarget::from_opaque_bytes(b"unrelated"),
    ];
    host.lock()
        .unwrap()
        .group_membership
        .push((member.clone(), group.clone()));
    let mut root = root_with_host(
        projection_with_group_actions(1, group.clone(), member.clone()),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    click_menu_action(
        &context,
        &mut root,
        button_bounds(&initial, "操作グループ"),
        "Close group",
    );
    let state = host.lock().unwrap();
    assert_eq!(state.closed_groups, vec![group]);
    assert_eq!(state.closed, vec![member]);
    assert_eq!(
        state.tab_order,
        vec![TabStripTabTarget::from_opaque_bytes(b"unrelated")]
    );
    assert!(state.group_order.is_empty());
    assert!(state.group_membership.is_empty());
}
