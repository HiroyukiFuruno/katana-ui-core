use super::*;

#[test]
fn public_root_inline_rename_escape_and_swatch_update_host_state() {
    let group = TabStripGroupTarget::from_opaque_bytes(b"rename-group");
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
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::Text("日本語⭐️".to_owned()),
            egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert_eq!(
        host.lock().unwrap().renamed_groups,
        vec![(group.clone(), "日本語⭐️".to_owned())]
    );
    root.synchronize_with_lease(lease_for(
        2,
        projection_with_popup_named(2, group.clone(), false, false, "日本語⭐️"),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let renamed = frame(&context, &mut root, Vec::new());
    assert!(button_bounds(&renamed, "日本語⭐️").is_positive());

    root.synchronize_with_lease(lease_for(
        3,
        projection_with_popup_named(3, group.clone(), false, true, "日本語⭐️"),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    frame(&context, &mut root, Vec::new());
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
    assert_eq!(host.lock().unwrap().renamed_groups.len(), 1);

    root.synchronize_with_lease(lease_for(
        4,
        projection_with_popup_named(4, group.clone(), false, false, "日本語⭐️"),
        HostPort(Arc::clone(&host)),
    ))
    .unwrap();
    let group_frame = frame(&context, &mut root, Vec::new());
    let group_point = button_bounds(&group_frame, "日本語⭐️").center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(group_point),
            egui::Event::PointerButton {
                pos: group_point,
                button: egui::PointerButton::Secondary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: group_point,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    let popup = frame(&context, &mut root, Vec::new());
    let swatch = button_bounds(&popup, "青").center();
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: swatch,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: swatch,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(host.lock().unwrap().recolored_groups.len(), 1);
}

pub(super) fn inline_rename_key_events(
    key: egui::Key,
    modifiers: egui::Modifiers,
) -> Vec<egui::Event> {
    [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .collect()
}
