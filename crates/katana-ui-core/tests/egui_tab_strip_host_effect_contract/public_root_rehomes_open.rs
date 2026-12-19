use super::*;

#[test]
fn public_root_rehomes_open_tab_menu_by_opaque_target_after_reorder() {
    let tab_a = TabStripTabTarget::from_opaque_bytes(b"menu-reorder-a");
    let tab_b = TabStripTabTarget::from_opaque_bytes(b"menu-reorder-b");
    let group = TabStripGroupTarget::from_opaque_bytes(b"menu-reorder-group");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let menu = || {
        TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
            TabStripText::new("Pin"),
            TabStripText::new("Pin"),
            TabStripMenuOperation::SetPinned(true),
        ))
    };
    let projection = |revision, first, second| {
        TabStripProjection::new(
            revision,
            TabStripCorrelation::from_opaque_bytes(b"menu-reorder"),
        )
        .tab(TabStripTabDescriptor::new(first, TabStripText::new("同じ名前")).context_menu(menu()))
        .tab(TabStripTabDescriptor::new(second, TabStripText::new("同じ名前")).context_menu(menu()))
        .group(TabStripGroupDescriptor::new(
            group.clone(),
            TabStripText::new("group"),
        ))
    };
    let mut root = root_with_host(
        projection(1, tab_a.clone(), tab_b.clone()),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let mut initial_tabs = button_bounds_all(&initial, "同じ名前");
    assert_eq!(initial_tabs.len(), 2);
    initial_tabs.sort_by(|left, right| left.min.x.total_cmp(&right.min.x));
    let tab = initial_tabs[0];
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(tab.center()),
            egui::Event::PointerButton {
                pos: tab.center(),
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: tab.center(),
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    let opened = frame(&context, &mut root, Vec::new());
    let _opened_pin = button_bounds(&opened, "Pin");

    root.synchronize_with_lease(lease_for(
        2,
        projection(2, tab_b.clone(), tab_a.clone()),
        HostPort(Arc::clone(&host)),
    ))
    .expect("reordered lease should synchronize");
    let reordered = frame(&context, &mut root, Vec::new());
    let pin = button_bounds(&reordered, "Pin");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(pin.center()),
            egui::Event::PointerButton {
                pos: pin.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: pin.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    assert_eq!(host.lock().unwrap().pinned, vec![tab_a.clone()]);

    let after_pin = frame(&context, &mut root, Vec::new());
    let mut reordered_tabs = button_bounds_all(&after_pin, "同じ名前");
    assert_eq!(reordered_tabs.len(), 2);
    reordered_tabs.sort_by(|left, right| left.min.x.total_cmp(&right.min.x));
    let reordered_a = reordered_tabs[1];
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(reordered_a.center()),
            egui::Event::PointerButton {
                pos: reordered_a.center(),
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: reordered_a.center(),
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::default(),
        }],
    );
    let reopened = frame(&context, &mut root, Vec::new());
    let old_pin = button_bounds(&reopened, "Pin");
    let operations_before_remove = host.lock().unwrap().operations;

    let removed_target_projection =
        TabStripProjection::new(3, TabStripCorrelation::from_opaque_bytes(b"menu-reorder"))
            .tab(
                TabStripTabDescriptor::new(tab_b, TabStripText::new("同じ名前"))
                    .context_menu(menu()),
            )
            .group(TabStripGroupDescriptor::new(
                group,
                TabStripText::new("group"),
            ));
    root.synchronize_with_lease(lease_for(
        3,
        removed_target_projection,
        HostPort(Arc::clone(&host)),
    ))
    .expect("removed target lease should synchronize");
    let closed = frame(&context, &mut root, Vec::new());
    assert!(button_bounds_all(&closed, "Pin").is_empty());
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(old_pin.center()),
            egui::Event::PointerButton {
                pos: old_pin.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
            egui::Event::PointerButton {
                pos: old_pin.center(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            },
        ],
    );
    let host = host.lock().unwrap();
    assert_eq!(host.operations, operations_before_remove);
    assert_eq!(host.pinned, vec![tab_a]);
}
