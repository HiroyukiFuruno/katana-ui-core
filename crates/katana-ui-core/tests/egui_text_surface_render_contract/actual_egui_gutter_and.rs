use super::*;

#[test]
fn actual_egui_gutter_and_context_requests_use_the_current_frame_targets() {
    let context = egui::Context::default();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut surface = surface();
    let gutter_point = egui::pos2(GUTTER_CLICK_X, SURFACE_CLICK_Y);

    let _ = run_frame(&context, &mut adapter, &mut surface, Vec::new());

    let pressed = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(
            gutter_point,
            egui::PointerButton::Primary,
            true,
        )],
    );
    let gutter = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(
            gutter_point,
            egui::PointerButton::Primary,
            false,
        )],
    );
    let pressed = pressed.expect("gutter press renders");
    assert!(
        !pressed
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::GutterRowActivated { .. }))
    );
    assert!(gutter.is_ok());
    let Some(gutter) = gutter.ok() else {
        return;
    };
    assert!(
        gutter
            .events
            .contains(&TextSurfaceEvent::GutterRowActivated { logical_row: 0 })
    );

    assert_eq!(
        gutter
            .events
            .iter()
            .filter(|event| matches!(event, TextSurfaceEvent::GutterRowActivated { .. }))
            .count(),
        1
    );

    let _ = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(
            gutter_point,
            egui::PointerButton::Secondary,
            true,
        )],
    );
    let context_target = run_frame(
        &context,
        &mut adapter,
        &mut surface,
        vec![pointer_button(
            gutter_point,
            egui::PointerButton::Secondary,
            false,
        )],
    );
    assert!(context_target.is_ok());
    let Some(context_target) = context_target.ok() else {
        return;
    };
    assert!(
        context_target
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::ContextTargetRequested { .. }))
    );
}
