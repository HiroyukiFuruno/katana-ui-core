use super::*;

#[test]
fn public_root_escape_cancels_on_start_host_after_multiple_valid_lease_syncs() {
    let source = TabStripTabTarget::from_opaque_bytes(b"drag-first");
    let destination = TabStripTabTarget::from_opaque_bytes(b"drag-second");
    let old_host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let latest_host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let intermediate_host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
    let old_correlation = TabStripCorrelation::from_opaque_bytes(b"escape-old");
    let middle_correlation = TabStripCorrelation::from_opaque_bytes(b"escape-middle");
    let latest_correlation = TabStripCorrelation::from_opaque_bytes(b"escape-latest");
    let old_accepted = Arc::new(Mutex::new(old_correlation.clone()));
    let middle_accepted = Arc::new(Mutex::new(middle_correlation.clone()));
    let latest_accepted = Arc::new(Mutex::new(latest_correlation.clone()));
    let mut root = root_with_port(
        draggable_projection_with_correlation(
            1,
            old_correlation.clone(),
            source.clone(),
            destination.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&old_host),
            accepted: old_accepted,
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_point = button_bounds(&initial, "ドラッグタブ").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_point),
            egui::Event::PointerButton {
                pos: source_point,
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
            source_point.x + 10.0,
            source_point.y,
        ))],
    );
    assert_eq!(old_host.lock().unwrap().operations, 1);
    root.synchronize_with_lease(lease_with_port(
        2,
        draggable_projection_with_correlation(
            2,
            middle_correlation,
            source.clone(),
            destination.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&intermediate_host),
            accepted: middle_accepted,
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    ))
    .expect("first valid lease should retain the start host");
    root.synchronize_with_lease(lease_with_port(
        3,
        draggable_projection_with_correlation(
            3,
            latest_correlation,
            source.clone(),
            destination.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&latest_host),
            accepted: latest_accepted,
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    ))
    .expect("second valid lease should retain the same start host");
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let old_state = old_host.lock().unwrap();
    assert!(old_state.active_drag.is_none());
    assert_eq!(old_state.operations, 2);
    assert_eq!(
        old_state.tab_order,
        vec![source.clone(), destination.clone()]
    );
    drop(old_state);
    assert_eq!(intermediate_host.lock().unwrap().operations, 0);
    assert_eq!(latest_host.lock().unwrap().operations, 0);
    frame(&context, &mut root, Vec::new());
    assert_eq!(old_host.lock().unwrap().operations, 2);

    let latest = frame(&context, &mut root, Vec::new());
    let source_point = button_bounds(&latest, "ドラッグタブ").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(source_point),
            egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: source_point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(latest_host.lock().unwrap().selected, Some(source));
    assert_eq!(latest_host.lock().unwrap().operations, 1);
}
