use super::*;

#[test]
fn public_root_group_collapse_and_expand_survive_host_reprojection() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"collapse-group");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let mut root = root_with_host(
        projection_with_popup(1, group.clone(), false, false),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let first = frame(&context, &mut root, Vec::new());
    let point = button_bounds(&first, "グループ").center();
    let click = |point| {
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
        ]
    };
    frame(&context, &mut root, click(point));
    assert_eq!(
        host.lock().unwrap().collapsed_groups,
        vec![(group.clone(), true)]
    );
    root.synchronize_with_lease(lease_for(
        2,
        projection_with_popup(2, group.clone(), true, false),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let collapsed = frame(&context, &mut root, Vec::new());
    frame(
        &context,
        &mut root,
        click(button_bounds(&collapsed, "グループ").center()),
    );
    assert_eq!(host.lock().unwrap().collapsed_groups, vec![(group, false)]);
}

#[test]
fn public_root_tab_drag_updates_host_order_once_and_reprojects_bounds() {
    let first = TabStripTabTarget::from_opaque_bytes(b"drag-first");
    let second = TabStripTabTarget::from_opaque_bytes(b"drag-second");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    host.lock().unwrap().tab_order = vec![first.clone(), second.clone()];
    let mut root = root_with_host(
        projection_with_draggable_tabs(1, first.clone(), second.clone()),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source = button_bounds(&initial, "移動先").center();
    let destination = button_bounds(&initial, "ドラッグタブ");
    let drop = egui::pos2(destination.min.x + 1.0, destination.center().y);
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source),
            egui::Event::PointerButton {
                pos: source,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(&context, &mut root, vec![egui::Event::PointerMoved(drop)]);
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: drop,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(
        host.lock().unwrap().tab_order,
        vec![second.clone(), first.clone()]
    );
    assert_eq!(host.lock().unwrap().operations, 2);
    root.synchronize_with_lease(lease_for(
        2,
        projection_with_draggable_tabs(2, second.clone(), first.clone()),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let reordered = frame(&context, &mut root, Vec::new());
    let reordered_destination = button_bounds(&reordered, "移動先");
    let reordered_source = button_bounds(&reordered, "ドラッグタブ");
    assert!(
        reordered_destination.min.x < reordered_source.min.x,
        "destination={reordered_destination:?} source={reordered_source:?}"
    );
}
