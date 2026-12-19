use super::*;

#[test]
fn actual_egui_floating_dropdown_keeps_menu_pointer_inside_and_escape_closes_menu_first() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut floating = floating_menu();
    let _ = floating.apply_action(FloatingCommandToolbarAction::Open);
    let mut initial_output = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        Vec::new(),
        &mut initial_output,
    );
    let initial = expect_output(initial_output);
    let action_point = center(
        initial
            .record
            .as_ref()
            .expect("floating menu toolbar did not render")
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
    let opened = expect_output(release);
    let item_point = center(
        opened
            .record
            .as_ref()
            .and_then(|record| record.toolbar.dropdown.as_ref())
            .expect("floating dropdown did not render")
            .items[0]
            .bounds,
    );

    let mut item_press = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![pointer_button(item_point, true)],
        &mut item_press,
    );
    let item_press = expect_output(item_press);
    assert!(
        !item_press
            .events
            .iter()
            .any(|event| matches!(event, FloatingCommandToolbarEvent::Closed { .. }))
    );

    let mut escape = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![key_event(egui::Key::Escape)],
        &mut escape,
    );
    let escape = expect_output(escape);
    assert!(floating.is_open());
    assert!(
        escape
            .events
            .contains(&FloatingCommandToolbarEvent::Toolbar {
                event: CommandChromeToolbarEvent::DropdownClosed {
                    action_id: "code-block".into(),
                    reason: CommandChromeDropdownCloseReason::Escape,
                },
            })
    );
    assert!(
        !escape
            .events
            .iter()
            .any(|event| matches!(event, FloatingCommandToolbarEvent::Closed { .. }))
    );

    let mut second_escape = None;
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut floating,
        vec![key_event(egui::Key::Escape)],
        &mut second_escape,
    );
    let second_escape = expect_output(second_escape);
    assert!(!floating.is_open());
    assert!(
        second_escape
            .events
            .contains(&FloatingCommandToolbarEvent::Closed {
                reason: FloatingCommandToolbarCloseReason::Escape,
            })
    );
}
