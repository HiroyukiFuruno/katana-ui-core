use super::*;

#[test]
fn public_full_root_rename_on_change_reports_start_ime_names_empty_and_enter() {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let names = Arc::new(Mutex::new(Vec::new()));
    let port = RecordingPort {
        starts: Arc::clone(&starts),
        names: Arc::clone(&names),
    };
    let lease = TabStripProjectionLease::new(projection(1, true)).with_proposal_port(port);
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease::new(
                token(1),
                |_| Ok(None),
            )
            .with_tab_strip(lease),
        )
        .unwrap();
    let context = egui::Context::default();
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    frame(&context, &mut root, Vec::new());
    assert_eq!(
        starts.lock().unwrap().len(),
        1,
        "inline start is delivered once"
    );
    let started = starts.lock().unwrap();
    assert_eq!(
        started[0].0,
        TabStripGroupTarget::from_opaque_bytes(b"rename-group")
    );
    assert_eq!(
        started[0].1,
        TabStripCorrelation::from_opaque_bytes(b"rename-correlation")
    );
    drop(started);
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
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
            modifiers: egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "にほんご".to_owned(),
            active_range_chars: None,
        })],
    );
    assert!(
        names.lock().unwrap().is_empty(),
        "preedit alone must not submit a name"
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語 ⭐️".to_owned(),
        ))],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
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
            modifiers: egui::Modifiers {
                command: true,
                ..egui::Modifiers::default()
            },
        }],
    );
    frame(
        &context,
        &mut root,
        vec![egui::Event::Key {
            key: egui::Key::Backspace,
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
            key: egui::Key::Backspace,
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
    frame(&context, &mut root, Vec::new());
    let recorded_names = names.lock().unwrap().clone();
    assert!(
        recorded_names.windows(2).all(|pair| pair[0] != pair[1]),
        "each input receipt represents a distinct text change"
    );
    assert_eq!(
        recorded_names
            .iter()
            .filter(|name| name.as_str() == "日本語 ⭐️")
            .count(),
        1,
        "IME commit is delivered exactly once"
    );
    assert_eq!(
        recorded_names.iter().filter(|name| name.is_empty()).count(),
        1,
        "Enter submits the empty replacement exactly once"
    );
}
