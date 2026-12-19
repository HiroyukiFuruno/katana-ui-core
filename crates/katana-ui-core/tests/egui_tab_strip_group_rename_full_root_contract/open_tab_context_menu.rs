use super::*;

#[test]
fn open_tab_context_menu_blocks_group_inline_rename_until_outside_dismissal() {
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
            .with_tab_strip(
                TabStripProjectionLease::new(tab_menu_projection(1, false))
                    .with_proposal_port(port()),
            ),
        )
        .unwrap();
    let context = egui::Context::default();
    let initial = frame(&context, &mut root, Vec::new());
    let tab = access_bounds(&initial, "Menu tab");
    let tab_center = tab.center();
    frame(
        &context,
        &mut root,
        vec![
            egui::Event::PointerMoved(tab_center),
            egui::Event::PointerButton {
                pos: tab_center,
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
            pos: tab_center,
            button: egui::PointerButton::Secondary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(tab_menu_projection(2, true)).with_proposal_port(port()),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert!(
        starts.lock().unwrap().is_empty(),
        "an unrelated open tab menu blocks inline rename"
    );

    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(1100.0, 600.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::PointerButton {
            pos: egui::pos2(1100.0, 600.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    let started = starts.lock().unwrap();
    assert_eq!(started.len(), 1, "dismissal permits one committed receipt");
    assert_eq!(
        started[0].0,
        TabStripGroupTarget::from_opaque_bytes(b"rename-group")
    );
    assert_eq!(
        started[0].1,
        TabStripCorrelation::from_opaque_bytes(b"rename-correlation")
    );
    assert!(names.lock().unwrap().is_empty());
}
