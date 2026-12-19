use super::*;

#[test]
fn public_root_rejecting_drag_cancel_keeps_old_frame_until_retry_succeeds() {
    let source = TabStripTabTarget::from_opaque_bytes(b"cancel-source");
    let destination = TabStripTabTarget::from_opaque_bytes(b"cancel-destination");
    let host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let reject_next = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let router_markers = Arc::new(Mutex::new(Vec::new()));
    let active_root_router = Arc::new(Mutex::new(String::new()));
    let port = || RejectOncePort {
        state: Arc::clone(&host),
        reject_next: Arc::clone(&reject_next),
        router_markers: Arc::clone(&router_markers),
    };
    let projection = |revision, correlation, source, destination| {
        TabStripProjection::new(revision, correlation)
            .tab(
                TabStripTabDescriptor::new(source, TabStripText::new("旧本文")).capabilities(
                    TabStripTabCapabilities::new()
                        .selectable(true)
                        .draggable(true),
                ),
            )
            .tab(
                TabStripTabDescriptor::new(destination, TabStripText::new("旧相手")).capabilities(
                    TabStripTabCapabilities::new()
                        .selectable(true)
                        .draggable(true),
                ),
            )
    };
    let old_correlation = TabStripCorrelation::from_opaque_bytes(b"cancel-old");
    let new_correlation = TabStripCorrelation::from_opaque_bytes(b"cancel-new");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_body(
            1,
            "old body",
            projection(
                1,
                old_correlation.clone(),
                source.clone(),
                destination.clone(),
            ),
            port(),
            Arc::clone(&active_root_router),
            "old router",
        ))
        .unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_bounds = button_bounds(&initial, "旧本文");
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
    assert_eq!(host.lock().unwrap().active_drag, Some(source.clone()));
    assert_eq!(
        *router_markers.lock().unwrap(),
        vec![old_correlation.clone()]
    );

    reject_next.store(true, std::sync::atomic::Ordering::Release);
    let replacement = || {
        TabStripProjection::new(2, new_correlation.clone()).tab(
            TabStripTabDescriptor::new(destination.clone(), TabStripText::new("新本文"))
                .capabilities(
                    TabStripTabCapabilities::new()
                        .selectable(true)
                        .draggable(true),
                ),
        )
    };
    assert!(
        root.synchronize_with_lease(lease_with_body(
            2,
            "new body",
            replacement(),
            port(),
            Arc::clone(&active_root_router),
            "new router"
        ))
        .is_err()
    );
    let (retained_record, retained) = frame_with_record(&context, &mut root, Vec::new());
    assert_eq!(retained_record.record().presentation_revision(), 1);
    assert_eq!(text_input_value(&retained), Some("old body".to_owned()));
    assert_eq!(*active_root_router.lock().unwrap(), "old router");
    assert!(button_bounds(&retained, "旧本文").is_positive());
    assert_eq!(host.lock().unwrap().active_drag, Some(source.clone()));
    assert_eq!(host.lock().unwrap().operations, 1);
    assert_eq!(
        *router_markers.lock().unwrap(),
        vec![old_correlation.clone()]
    );

    root.synchronize_with_lease(lease_with_body(
        2,
        "new body",
        replacement(),
        port(),
        Arc::clone(&active_root_router),
        "new router",
    ))
    .expect("retry with the same revision should commit after cancellation succeeds");
    let (fresh_record, fresh) = frame_with_record(&context, &mut root, Vec::new());
    assert_eq!(fresh_record.record().presentation_revision(), 2);
    assert_eq!(text_input_value(&fresh), Some("new body".to_owned()));
    assert_eq!(*active_root_router.lock().unwrap(), "new router");
    assert!(button_bounds(&fresh, "新本文").is_positive());
    assert_eq!(host.lock().unwrap().active_drag, None);
    assert_eq!(host.lock().unwrap().operations, 2);
    assert_eq!(
        *router_markers.lock().unwrap(),
        vec![old_correlation.clone(), old_correlation.clone()]
    );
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
    assert_eq!(host.lock().unwrap().active_drag, None);
    let new_tab = button_bounds(&fresh, "新本文").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(new_tab),
            egui::Event::PointerButton {
                pos: new_tab,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: new_tab,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(
        router_markers.lock().unwrap().last().cloned(),
        Some(new_correlation)
    );
    assert_eq!(host.lock().unwrap().selected, Some(destination));
}
