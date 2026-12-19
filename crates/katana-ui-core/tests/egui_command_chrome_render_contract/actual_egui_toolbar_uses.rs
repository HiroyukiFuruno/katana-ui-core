use super::*;

#[test]
fn actual_egui_toolbar_uses_kuc_rasters_accesskit_and_typed_events() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut toolbar = toolbar(false);
    let mut output = None;
    let mut full_output = run_frame_preserving_textures(
        &context,
        &mut adapter,
        &mut toolbar,
        Vec::new(),
        &mut output,
    );

    assert!(output.is_some());
    let Some(output) = output else {
        return;
    };
    assert!(output.is_ok());
    let Ok(output) = output else {
        return;
    };
    assert_eq!(1, output.record.actions.len());
    assert!(output.record.actions[0].icon_raster_identity.is_some());
    assert!(output.record.actions[0].label_raster_identity.is_some());

    let Some(icon_identity) = output.record.actions[0].icon_raster_identity.as_deref() else {
        return;
    };
    assert!(
        output
            .artifact
            .paint_plan
            .operations
            .iter()
            .any(|operation| match &operation.kind {
                CommandChromePaintOperationKind::Texture { texture, .. } => {
                    texture.identity == icon_identity && texture.width > 0 && texture.height > 0
                }
                CommandChromePaintOperationKind::Fill { .. }
                | CommandChromePaintOperationKind::RoundedFill { .. } => false,
            })
    );
    assert!(!full_output.textures_delta.set.is_empty());
    full_output.textures_delta.clear();
    let Some(update) = full_output.platform_output.accesskit_update else {
        panic!("the enabled egui context did not emit an AccessKit tree update");
    };
    assert!(update.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::Button && node.label() == Some("太字 ⭐️")
    }));

    let bounds = output.record.actions[0].bounds;
    let point = egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    );
    let mut press = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(point, true)],
        &mut press,
    );
    let mut release = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![pointer_button(point, false)],
        &mut release,
    );
    let Some(release) = release else {
        return;
    };
    assert!(release.is_ok());
    let Ok(release) = release else {
        return;
    };
    assert!(
        release
            .events
            .contains(&CommandChromeToolbarEvent::CommandActivated {
                action_id: "bold".into(),
            })
    );

    let mut keyboard = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut toolbar,
        vec![key_event(egui::Key::Home), key_event(egui::Key::Enter)],
        &mut keyboard,
    );
    let Some(keyboard) = keyboard else {
        return;
    };
    assert!(keyboard.is_ok());
    let Ok(keyboard) = keyboard else {
        return;
    };
    assert!(
        keyboard
            .events
            .contains(&CommandChromeToolbarEvent::CommandActivated {
                action_id: "bold".into(),
            })
    );
}

pub(super) fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

pub(super) fn key_event(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    }
}
