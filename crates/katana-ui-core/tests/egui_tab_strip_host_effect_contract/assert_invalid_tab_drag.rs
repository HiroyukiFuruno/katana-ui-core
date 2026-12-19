use super::*;

pub(super) fn assert_invalid_tab_drag_clears_and_allows_next_drag(disable_source: bool) {
    let source = TabStripTabTarget::from_opaque_bytes(b"drag-removed-source");
    let destination = TabStripTabTarget::from_opaque_bytes(b"drag-removed-destination");
    let replacement = TabStripTabTarget::from_opaque_bytes(b"drag-replacement");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let draggable = |target: TabStripTabTarget, label: &str| {
        TabStripTabDescriptor::new(target, TabStripText::new(label)).capabilities(
            TabStripTabCapabilities::new()
                .draggable(true)
                .accepts_tab_drop(true),
        )
    };
    let mut root = root_with_host(
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"drag-remove"))
            .tab(draggable(source.clone(), "source"))
            .tab(draggable(destination.clone(), "destination")),
        Arc::clone(&host),
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_bounds = button_bounds(&initial, "source");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_bounds.center()),
            egui::Event::PointerButton {
                pos: source_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(egui::pos2(
            source_bounds.center().x + 10.0,
            source_bounds.center().y,
        ))],
    );
    assert_eq!(host.lock().unwrap().operations, 1);

    let mut next_projection =
        TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"drag-remove"))
            .tab(draggable(destination.clone(), "destination"));
    if disable_source {
        next_projection = next_projection.tab(TabStripTabDescriptor::new(
            source.clone(),
            TabStripText::new("source"),
        ));
    }
    root.synchronize_with_lease(lease_for(2, next_projection, HostPort(Arc::clone(&host))))
        .unwrap();
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: source_bounds.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(host.lock().unwrap().operations, 2);

    host.lock().unwrap().tab_order = vec![replacement.clone(), destination.clone()];
    root.synchronize_with_lease(lease_for(
        3,
        TabStripProjection::new(3, TabStripCorrelation::from_opaque_bytes(b"drag-remove"))
            .tab(draggable(replacement.clone(), "replacement"))
            .tab(draggable(destination.clone(), "destination")),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let next = frame(&context, &mut root, Vec::new());
    let replacement_bounds = button_bounds(&next, "replacement");
    let destination_bounds = button_bounds(&next, "destination");
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(replacement_bounds.center()),
            egui::Event::PointerButton {
                pos: replacement_bounds.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let drop = egui::pos2(
        destination_bounds.max.x - 1.0,
        destination_bounds.center().y,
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
    let host = host.lock().unwrap();
    assert_eq!(host.operations, 4);
    assert!(host.active_drag.is_none());
    assert_eq!(host.tab_order, vec![destination, replacement]);
}
