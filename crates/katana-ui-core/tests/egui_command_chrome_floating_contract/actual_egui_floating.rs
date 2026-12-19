use super::*;

#[test]
fn actual_egui_floating_toolbar_maps_click_and_close_to_core_events() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating(false);
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut initial = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut initial,
    );
    let initial = expect_output(initial);
    let action_point = center(
        initial
            .record
            .as_ref()
            .expect("the open toolbar had no frame record")
            .toolbar
            .actions[0]
            .bounds,
    );

    let mut press = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(action_point, true)],
        &mut press,
    );
    let mut release = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(action_point, false)],
        &mut release,
    );
    let release = expect_output(release);
    let release_artifact = release
        .artifact
        .as_ref()
        .expect("an open floating toolbar did not produce an artifact");
    assert_eq!(release.record.as_ref(), Some(&release_artifact.record));
    assert_eq!(release.events, release_artifact.events);
    assert!(
        release
            .events
            .contains(&FloatingCommandToolbarEvent::FocusRetained)
    );
    assert!(release
        .events
        .contains(&FloatingCommandToolbarEvent::Toolbar {
        event:
            katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent::CommandActivated {
                action_id: "bold".into(),
            },
    }));

    let mut outside = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(
            egui::pos2(SCREEN_WIDTH - 8.0, SCREEN_HEIGHT - 8.0),
            true,
        )],
        &mut outside,
    );
    let outside = expect_output(outside);
    assert!(outside.record.is_none());
    assert!(outside.artifact.is_none());
    assert!(
        outside
            .events
            .contains(&FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::OutsideClick,
            })
    );
    assert!(
        outside
            .events
            .contains(&FloatingCommandToolbarEvent::FocusReturnRequested {
                target: UiNodeId::new("editor-surface"),
            })
    );
}

#[test]
fn actual_egui_floating_toolbar_artifact_hashes_are_deterministic() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating(false);
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);

    let mut first = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut first,
    );
    let first = expect_output(first);
    let first_artifact = first
        .artifact
        .as_ref()
        .expect("the first floating toolbar frame did not produce an artifact");

    let mut second = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut second,
    );
    let second = expect_output(second);
    let second_artifact = second
        .artifact
        .as_ref()
        .expect("the second floating toolbar frame did not produce an artifact");

    assert_eq!(first.record, second.record);
    assert_eq!(first.events, second.events);
    assert_eq!(first_artifact.record, second_artifact.record);
    assert_eq!(first_artifact.paint_plan, second_artifact.paint_plan);
    assert_eq!(
        first_artifact.frame_record_hash,
        second_artifact.frame_record_hash
    );
    assert_eq!(
        first_artifact.paint_plan_hash,
        second_artifact.paint_plan_hash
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
