use super::*;

pub(super) fn lease() -> EditorViewportProjectionLease {
    EditorViewportProjectionLease::new(
        UiImageSurfaceProps::new("preview", 2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255])
            .expect("valid preview")
            .accessibility_label("Preview"),
    )
}

#[test]
fn split_layout_is_non_overlapping_and_preview_paints_real_rgba() {
    let context = egui::Context::default();
    let mut lease = lease();
    let mut texture = None;
    let mut painter = NavigationPainter::new();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let mut observed = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        let body = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0));
        let layout = layout(ui, body, &mut lease);
        assert!(layout.document.max.x < layout.preview.min.x);
        assert_eq!(layout.document.min, body.min);
        assert_eq!(layout.preview.max, body.max);
        observed = Some(
            render_preview(
                ui,
                layout.preview,
                &lease,
                &mut texture,
                &mut painter,
                &style,
                [7, 8, 9, 255],
            )
            .expect("preview output"),
        );
    });
    output.textures_delta.clear();
    let observed = observed.expect("preview output");
    assert_eq!(observed.paint_plan.operations.len(), 2);
    let TextSurfacePaintOperationKind::Texture { texture, .. } =
        &observed.paint_plan.operations[1].kind
    else {
        panic!("preview must retain a texture operation");
    };
    assert_eq!(texture.rgba_pixels, vec![1, 2, 3, 255, 4, 5, 6, 255]);
}

#[test]
fn split_handle_routes_drag_and_keyboard_updates_through_the_real_egui_frame() {
    let context = egui::Context::default();
    let body = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0));
    let mut lease = lease();
    let handle = egui::pos2(200.0, 50.0);

    render_layout_events(
        &context,
        &mut lease,
        body,
        Some(body),
        vec![egui::Event::PointerMoved(handle)],
    );

    render_layout_events(
        &context,
        &mut lease,
        body,
        Some(body),
        vec![layout_primary_button(handle, true)],
    );
    let before_drag = lease.split_ratio_percent;
    render_layout_events(
        &context,
        &mut lease,
        body,
        None,
        vec![egui::Event::PointerMoved(egui::pos2(240.0, 50.0))],
    );
    assert_ne!(lease.split_ratio_percent, before_drag);

    render_layout_events(
        &context,
        &mut lease,
        body,
        None,
        vec![layout_primary_button(egui::pos2(240.0, 50.0), false)],
    );
    let before_keyboard = lease.split_ratio_percent;
    render_layout_events(
        &context,
        &mut lease,
        body,
        None,
        vec![layout_pressed_key(egui::Key::ArrowLeft)],
    );
    assert_eq!(lease.split_ratio_percent, before_keyboard - 1);
}

#[test]
fn split_handle_arrow_right_from_focused_handle_increments_ratio_in_real_egui_input() {
    let context = egui::Context::default();
    let body = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0));
    let mut lease = lease();
    let handle = egui::pos2(200.0, 50.0);

    render_layout_events(
        &context,
        &mut lease,
        body,
        Some(body),
        vec![egui::Event::PointerMoved(handle)],
    );
    render_layout_events(
        &context,
        &mut lease,
        body,
        Some(body),
        vec![
            layout_primary_button(handle, true),
            layout_primary_button(handle, false),
        ],
    );

    let before_focus = lease.split_ratio_percent;
    render_layout_events(
        &context,
        &mut lease,
        body,
        Some(body),
        vec![layout_pressed_key(egui::Key::ArrowRight)],
    );

    assert_eq!(lease.split_ratio_percent, before_focus + 1);
}

pub(super) fn render_layout_events(
    context: &egui::Context,
    lease: &mut EditorViewportProjectionLease,
    body: egui::Rect,
    screen_rect: Option<egui::Rect>,
    events: Vec<egui::Event>,
) {
    crate::egui::run_ui_discard(
        context,
        egui::RawInput {
            screen_rect,
            events,
            ..Default::default()
        },
        |ui| {
            let _ = layout(ui, body, lease);
        },
    );
}
