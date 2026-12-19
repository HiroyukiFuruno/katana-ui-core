use super::*;

#[test]
fn pointer_exclusion_keeps_a_focused_surface_focused_from_actual_raw_input() {
    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("excluded").value("one"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let layout = TextSurfaceLayout::new(
        "excluded-layout",
        UiRect::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    );
    let frame = surface.frame(&layout);
    let mut captured = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(100.0, TEST_SURFACE_HEIGHT as f32),
            )),
            events: vec![egui::Event::PointerButton {
                pos: egui::pos2(10.0, 10.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            let (_, response) = ui.allocate_exact_size(
                egui::vec2(100.0, TEST_SURFACE_HEIGHT as f32),
                egui::Sense::click_and_drag(),
            );
            captured = TextSurfaceInteraction::apply_interactions(
                ui,
                &response,
                &mut surface,
                &layout,
                &frame,
                &EguiTextSurfaceInputPolicy::default(),
                None,
                &[UiRect::new(0, 0, 20, TEST_SURFACE_HEIGHT)],
            );
        },
    );
    output.textures_delta.clear();

    assert!(captured.is_empty());
    assert!(surface.state().text_area.focused);
}

#[test]
fn retained_pointer_focus_reclaims_focus_after_unrelated_physical_input() {
    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("retained-focus").value("one"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let layout = TextSurfaceLayout::new(
        "retained-focus-layout",
        UiRect::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    );
    let frame = surface.frame(&layout);
    let (captured, response_id) = retained_focus_events(&context, &mut surface, &layout, &frame);

    assert!(captured.is_empty());
    assert_eq!(context.memory(|memory| memory.focused()), response_id);
    assert!(surface.state().text_area.focused);
}

pub(super) fn retained_focus_events(
    context: &egui::Context,
    surface: &mut TextSurface,
    layout: &TextSurfaceLayout,
    frame: &TextSurfaceFrameRecord,
) -> (Vec<TextSurfaceEvent>, Option<egui::Id>) {
    let mut response_id = None;
    let mut captured = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(UNRELATED_INPUT_WIDTH, UNRELATED_INPUT_HEIGHT),
            )),
            events: vec![egui::Event::PointerButton {
                pos: egui::pos2(220.0, 60.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ui| {
            let (_, response) = ui.allocate_exact_size(
                egui::vec2(100.0, TEST_SURFACE_HEIGHT as f32),
                egui::Sense::click_and_drag(),
            );
            ui.add(egui::Button::new("other focus owner"))
                .request_focus();
            response_id = Some(response.id);
            captured = TextSurfaceInteraction::apply_interactions(
                ui,
                &response,
                surface,
                layout,
                frame,
                &EguiTextSurfaceInputPolicy::default().with_retained_pointer_focus(),
                None,
                &[],
            );
        },
    );
    output.textures_delta.clear();
    (captured, response_id)
}

#[test]
fn focus_routes_release_pending_focus_and_reclaim_core_focus_without_pointer_input() {
    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("pending-release").value("one"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let layout = TextSurfaceLayout::new(
        "pending-release-layout",
        UiRect::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    );
    let frame = surface.frame(&layout);
    let released = pending_focus_release_events(&context, &mut surface, &layout, &frame);
    assert!(released.contains(&TextSurfaceEvent::FocusChanged(false)));
    assert!(!surface.state().text_area.focused);

    let context = egui::Context::default();
    let mut surface = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("core-refocus").value("one"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    ));
    let _ = surface.apply_action(TextSurfaceAction::SetFocus(true));
    let layout = TextSurfaceLayout::new(
        "core-refocus-layout",
        UiRect::new(0, 0, 100, TEST_SURFACE_HEIGHT),
    );
    let frame = surface.frame(&layout);
    let response_id = core_refocus_response_id(&context, &mut surface, &layout, &frame);
    assert_eq!(context.memory(|memory| memory.focused()), response_id);
}
