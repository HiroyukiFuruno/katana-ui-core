use super::*;

pub(super) fn commit_rearmed_inline_name(
    context: &egui::Context,
    root: &mut katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    name: &str,
) {
    frame(
        context,
        root,
        inline_rename_key_events(egui::Key::A, egui::Modifiers::COMMAND),
    );
    frame(context, root, vec![egui::Event::Text(name.to_owned())]);
    frame(
        context,
        root,
        inline_rename_key_events(egui::Key::Enter, egui::Modifiers::NONE),
    );
}

#[test]
fn public_root_rearms_inline_rename_only_after_request_is_cleared() {
    for confirm_first in [false, true] {
        let group = TabStripGroupTarget::from_opaque_bytes(b"inline-rearm-group");
        let host = Arc::new(Mutex::new(tab_host_effects::HostState::default()));
        let mut root = root_with_host(
            projection_with_popup_named(1, group.clone(), false, true, "グループ"),
            Arc::clone(&host),
        );
        let context = egui::Context::default();
        context.enable_accesskit();
        frame(&context, &mut root, Vec::new());
        let opened = frame(&context, &mut root, Vec::new());
        assert!(!button_bounds_all(&opened, "グループ名").is_empty());
        let current_name = if confirm_first {
            commit_rearmed_inline_name(&context, &mut root, "最初の名前");
            assert_eq!(
                host.lock().unwrap().renamed_groups,
                vec![(group.clone(), "最初の名前".to_owned())]
            );
            "最初の名前"
        } else {
            frame(
                &context,
                &mut root,
                inline_rename_key_events(egui::Key::Escape, egui::Modifiers::NONE),
            );
            assert!(host.lock().unwrap().renamed_groups.is_empty());
            "グループ"
        };
        let first_operations = usize::from(confirm_first);
        assert_eq!(host.lock().unwrap().operations, first_operations);
        for _ in 0..2 {
            let idle = frame(&context, &mut root, Vec::new());
            assert!(button_bounds_all(&idle, "グループ名").is_empty());
        }
        root.synchronize_with_lease(lease_for(
            2,
            projection_with_popup_named(2, group.clone(), false, true, current_name),
            HostPort(Arc::clone(&host)),
        ))
        .unwrap();
        let held = frame(&context, &mut root, Vec::new());
        assert!(button_bounds_all(&held, "グループ名").is_empty());
        assert_eq!(host.lock().unwrap().operations, first_operations);
        root.synchronize_with_lease(lease_for(
            3,
            projection_with_popup_named(3, group.clone(), false, false, current_name),
            HostPort(Arc::clone(&host)),
        ))
        .unwrap();
        let cleared = frame(&context, &mut root, Vec::new());
        assert!(button_bounds_all(&cleared, "グループ名").is_empty());
        root.synchronize_with_lease(lease_for(
            4,
            projection_with_popup_named(4, group.clone(), false, true, current_name),
            HostPort(Arc::clone(&host)),
        ))
        .unwrap();
        frame(&context, &mut root, Vec::new());
        let rearmed = frame(&context, &mut root, Vec::new());
        assert!(!button_bounds_all(&rearmed, "グループ名").is_empty());
        commit_rearmed_inline_name(&context, &mut root, "再要求後の名前");
        assert_eq!(
            host.lock().unwrap().renamed_groups,
            vec![(group.clone(), "再要求後の名前".to_owned())]
        );
        assert_eq!(host.lock().unwrap().operations, first_operations + 1);
        root.synchronize_with_lease(lease_for(
            5,
            projection_with_popup_named(5, group, false, true, "再要求後の名前"),
            HostPort(Arc::clone(&host)),
        ))
        .unwrap();
        let held_again = frame(&context, &mut root, Vec::new());
        assert!(button_bounds_all(&held_again, "グループ名").is_empty());
        assert_eq!(host.lock().unwrap().operations, first_operations + 1);
    }
}
