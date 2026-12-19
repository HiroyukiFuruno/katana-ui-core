use super::*;

#[test]
fn blocked_popup_or_non_editable_capability_does_not_start_until_released() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = || RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(TabStripProjectionLease::new(projection_variant(
                1,
                true,
                false,
                false,
                b"rename-group",
                b"rename-correlation",
                "Group name",
            ))
            .with_proposal_port(port())),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert!(
        starts.lock().unwrap().is_empty(),
        "blocked projection is fail-closed"
    );
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection_variant(
                2,
                true,
                true,
                true,
                b"rename-group",
                b"rename-correlation",
                "Group name",
            ))
            .with_proposal_port(port()),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert_eq!(
        starts.lock().unwrap().len(),
        1,
        "released projection starts once"
    );
    assert!(names.lock().unwrap().is_empty());
}

#[test]
fn discarded_pass_does_not_forward_old_rename_to_replacement_target() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port)),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame_discard(&context, &mut root);
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(replacement_projection()).with_proposal_port(
                RecordingPort {
                    starts: Arc::clone(&starts),
                    names: Arc::clone(&names),
                },
            ),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    let started = starts.lock().unwrap();
    assert_eq!(started.len(), 1);
    assert_eq!(
        started[0].0,
        TabStripGroupTarget::from_opaque_bytes(b"replacement-group")
    );
    assert_eq!(
        started[0].1,
        TabStripCorrelation::from_opaque_bytes(b"replacement-correlation")
    );
    assert!(names.lock().unwrap().is_empty());
}

#[test]
fn withdrawn_rename_request_does_not_deliver_its_pending_start() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let lease = |revision, requested| {
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(revision),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(revision, requested)).with_proposal_port(
                RecordingPort {
                    starts: Arc::clone(&starts),
                    ..Default::default()
                },
            ),
        )
    };
    let context = egui::Context::default();
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(1, true))
        .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert!(starts.lock().unwrap().is_empty());
    root.synchronize_with_lease(lease(2, false)).unwrap();
    for _ in 0..3 {
        frame(&context, &mut root, Vec::new());
    }
    assert!(starts.lock().unwrap().is_empty());
}
