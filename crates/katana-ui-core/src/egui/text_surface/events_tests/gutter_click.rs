use super::*;

#[test]
fn primary_pointer_on_gutter_returns_the_real_marker_event_before_text_dragging() {
    let context = egui::Context::default();
    let mut surface = gutter_surface();
    let layout = gutter_layout();
    let frame = surface.frame(&layout);
    let gutter_bounds = frame.gutter.first().expect("gutter frame exists").bounds;
    let pointer = egui::pos2(gutter_bounds.x as f32 + 1.0, gutter_bounds.y as f32 + 1.0);
    let _ = run_pointer_frame(
        &context,
        &mut surface,
        &layout,
        &frame,
        vec![egui::Event::PointerMoved(pointer)],
    );
    let pressed = run_pointer_frame(
        &context,
        &mut surface,
        &layout,
        &frame,
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(
        !pressed
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::GutterMarkerActivated { .. }))
    );
    let captured = run_pointer_frame(
        &context,
        &mut surface,
        &layout,
        &frame,
        vec![egui::Event::PointerButton {
            pos: pointer,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(captured.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::GutterMarkerActivated {
            logical_row: 0,
            marker_id,
        } if marker_id == "marker"
    )));
}
