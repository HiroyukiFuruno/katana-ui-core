use super::*;
use crate::text_surface::TextSurfaceFrameRecord;

const DRAG_VIEWPORT_HEIGHT: u32 = 40;
const DRAG_FRAME_HEIGHT: f32 = 40.0;
const POINTER_Y: f32 = 10.0;

#[test]
fn focused_hovered_surface_applies_smooth_wheel_scroll() {
    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("scroll").value("one\ntwo\nthree\nfour\nfive"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, 20),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let layout = TextSurfaceLayout::new("scroll-layout", UiRect::new(0, 0, 100, 100));
    let frame = surface.frame(&layout);
    let raw = egui::RawInput {
        events: vec![
            egui::Event::PointerMoved(egui::pos2(10.0, 10.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 12.0),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
            },
        ],
        ..Default::default()
    };
    let mut events = Vec::new();
    let mut output = context.run_ui(raw, |ui| {
        let (_, response) =
            ui.allocate_exact_size(egui::vec2(100.0, 20.0), egui::Sense::click_and_drag());
        response.request_focus();
        events = TextSurfaceInteraction::apply_interactions(
            ui,
            &response,
            &mut surface,
            &layout,
            &frame,
            &EguiTextSurfaceInputPolicy::default(),
            None,
            &[],
        );
    });
    output.textures_delta.clear();
    assert!(events.iter().any(|event| matches!(
        event,
        crate::text_surface::TextSurfaceEvent::Scrolled { .. }
    )));
}

#[test]
fn dragging_then_releasing_emits_selection_event_from_pointer_release() {
    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("drag").value("one\ntwo"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, DRAG_VIEWPORT_HEIGHT),
    ));
    let layout =
        TextSurfaceLayout::new("drag-layout", UiRect::new(0, 0, 100, DRAG_VIEWPORT_HEIGHT));
    let frame = surface.frame(&layout);

    let events = drag_then_release(&context, &mut surface, &layout, &frame);

    assert!(matches!(
        events.as_slice(),
        [crate::text_surface::TextSurfaceEvent::SelectionChanged {
            selection_start: 0,
            selection_end: 0,
        }]
    ));

    /* WHY: PointerRelease consumes the anchor on the actual drag_stopped branch, so a
    subsequent move must not continue the previous drag. */
    let after_release = run_drag_frame(
        &context,
        &mut surface,
        &layout,
        &frame,
        vec![egui::Event::PointerMoved(egui::pos2(40.0, 10.0))],
    );
    assert!(after_release.is_empty());
}

fn drag_then_release(
    context: &egui::Context,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    frame: &TextSurfaceFrameRecord,
) -> Vec<TextSurfaceEvent> {
    let _ = run_drag_frame(context, surface, layout, frame, Vec::new());
    let _ = run_drag_frame(
        context,
        surface,
        layout,
        frame,
        vec![pointer_button(10.0, true)],
    );
    let _ = run_drag_frame(
        context,
        surface,
        layout,
        frame,
        vec![egui::Event::PointerMoved(egui::pos2(30.0, 10.0))],
    );
    run_drag_frame(
        context,
        surface,
        layout,
        frame,
        vec![pointer_button(30.0, false)],
    )
}

fn pointer_button(x: f32, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: egui::pos2(x, POINTER_Y),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn run_drag_frame(
    context: &egui::Context,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    frame: &TextSurfaceFrameRecord,
    events: Vec<egui::Event>,
) -> Vec<TextSurfaceEvent> {
    let mut captured = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(100.0, DRAG_FRAME_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            let (_, response) = ui.allocate_exact_size(
                egui::vec2(100.0, DRAG_FRAME_HEIGHT),
                egui::Sense::click_and_drag(),
            );
            captured = TextSurfaceInteraction::apply_interactions(
                ui,
                &response,
                surface,
                layout,
                frame,
                &EguiTextSurfaceInputPolicy::default(),
                None,
                &[],
            );
        },
    );
    output.textures_delta.clear();
    captured
}
