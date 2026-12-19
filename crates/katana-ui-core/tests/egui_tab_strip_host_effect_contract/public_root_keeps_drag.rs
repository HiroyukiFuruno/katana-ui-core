use super::*;

#[test]
fn public_root_keeps_drag_terminal_on_start_host_across_valid_lease_sync() {
    let source = TabStripTabTarget::from_opaque_bytes(b"drag-first");
    let destination = TabStripTabTarget::from_opaque_bytes(b"drag-second");
    let old_host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let new_host = Arc::new(Mutex::new(tab_host_effects::HostState {
        tab_order: vec![source.clone(), destination.clone()],
        ..Default::default()
    }));
    let old_correlation = TabStripCorrelation::from_opaque_bytes(b"drag-old");
    let middle_correlation = TabStripCorrelation::from_opaque_bytes(b"drag-middle");
    let latest_correlation = TabStripCorrelation::from_opaque_bytes(b"drag-latest");
    let new_accepted = Arc::new(Mutex::new(middle_correlation.clone()));
    let mut root = root_with_port(
        draggable_projection_with_correlation(
            1,
            old_correlation.clone(),
            source.clone(),
            destination.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&old_host),
            accepted: Arc::new(Mutex::new(old_correlation.clone())),
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    );
    let context = egui::Context::default();
    context.enable_accesskit();
    let initial = frame(&context, &mut root, Vec::new());
    let source_bounds = button_bounds(&initial, "ドラッグタブ");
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
    assert_eq!(old_host.lock().unwrap().active_drag, Some(source.clone()));
    assert_eq!(old_host.lock().unwrap().operations, 1);

    root.synchronize_with_lease(lease_with_port(
        2,
        draggable_projection_with_correlation(
            2,
            middle_correlation.clone(),
            source.clone(),
            destination.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&new_host),
            accepted: Arc::clone(&new_accepted),
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    ))
    .expect("valid lease should preserve the active drag origin");
    let updated = frame(&context, &mut root, Vec::new());
    let destination_bounds = button_bounds(&updated, "移動先");
    let drop_point = egui::pos2(
        destination_bounds.max.x - 1.0,
        destination_bounds.center().y,
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerMoved(drop_point)],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: drop_point,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let old_state = old_host.lock().unwrap();
    assert!(old_state.active_drag.is_none());
    assert_eq!(old_state.operations, 2);
    assert_eq!(
        old_state.tab_order,
        vec![destination.clone(), source.clone()]
    );
    drop(old_state);
    let new_state = new_host.lock().unwrap();
    assert!(new_state.active_drag.is_none());
    assert_eq!(new_state.operations, 0);
    drop(new_state);

    *new_accepted.lock().unwrap() = latest_correlation.clone();
    root.synchronize_with_lease(lease_with_port(
        3,
        draggable_projection_with_correlation(
            3,
            latest_correlation.clone(),
            destination.clone(),
            source.clone(),
        ),
        CorrelatingPort {
            state: Arc::clone(&new_host),
            accepted: Arc::clone(&new_accepted),
            rejections: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        },
    ))
    .expect("subsequent lease should use the current host port");
    let current = frame(&context, &mut root, Vec::new());
    let current_target = button_bounds(&current, "移動先").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(current_target),
            egui::Event::PointerButton {
                pos: current_target,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: current_target,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(new_host.lock().unwrap().selected, Some(destination));
    assert_eq!(new_host.lock().unwrap().operations, 1);
}
