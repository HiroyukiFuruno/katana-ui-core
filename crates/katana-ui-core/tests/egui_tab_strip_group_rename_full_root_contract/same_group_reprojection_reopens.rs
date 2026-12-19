use super::*;

#[test]
fn same_group_reprojection_reopens_once_and_keeps_input_focus_without_duplicate_terminal_receipts()
{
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
                TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port()),
            ),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert_eq!(starts.lock().unwrap().len(), 1);

    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(2),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(2, false)).with_proposal_port(port()),
        ),
    )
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
    root.synchronize_with_lease(
        katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
            token(3),
            |_| Ok(None),
        )
        .with_tab_strip(
            TabStripProjectionLease::new(projection(3, true)).with_proposal_port(port()),
        ),
    )
    .unwrap();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert_eq!(starts.lock().unwrap().len(), 2, "reprojection reopens once");

    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "再投影入力".to_owned(),
        ))],
    );
    frame(&context, &mut root, Vec::new());
    assert_eq!(
        names.lock().unwrap().len(),
        1,
        "focus survives re-projection"
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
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
            key: egui::Key::Enter,
            physical_key: None,
            pressed: false,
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
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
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
    frame(&context, &mut root, Vec::new());
    assert_eq!(
        starts.lock().unwrap().len(),
        2,
        "terminal input does not reopen"
    );
    assert_eq!(
        names.lock().unwrap().len(),
        1,
        "Enter/Escape/outside do not duplicate"
    );
}
