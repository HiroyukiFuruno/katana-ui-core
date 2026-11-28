use super::*;
use crate::render_model::UiImageSurfaceProps;

fn lease() -> EditorViewportProjectionLease {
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
fn fit_modes_preserve_their_generic_geometry_contract() {
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0));
    assert_eq!(
        fitted_rect(bounds, 200, 100, UiImageSurfaceFit::Stretch),
        bounds
    );
    assert_eq!(
        fitted_rect(bounds, 200, 100, UiImageSurfaceFit::Contain).size(),
        egui::vec2(100.0, 50.0)
    );
    assert_eq!(
        fitted_rect(bounds, 200, 100, UiImageSurfaceFit::Cover).size(),
        egui::vec2(200.0, 100.0)
    );
    assert_eq!(
        fitted_rect(bounds, 40, 20, UiImageSurfaceFit::Original).size(),
        egui::vec2(40.0, 20.0)
    );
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

#[test]
fn preview_texture_is_freed_when_the_real_preview_identity_changes() {
    let context = egui::Context::default();
    let mut first = lease();
    let mut texture = None;
    let mut painter = NavigationPainter::new();
    let style = TextCommandSurfaceStyle::standard().expect("style");
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0));
        let _ = render_preview(
            ui,
            rect,
            &first,
            &mut texture,
            &mut painter,
            &style,
            [0, 0, 0, 255],
        );
    });
    let old = texture.as_ref().expect("first texture").1;
    let changed =
        crate::render_model::UiImageSurfaceProps::new("changed-preview", 1, 1, vec![9, 8, 7, 255])
            .expect("changed preview");
    first.preview = changed;
    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0));
        let _ = render_preview(
            ui,
            rect,
            &first,
            &mut texture,
            &mut painter,
            &style,
            [0, 0, 0, 255],
        );
    });
    assert_ne!(texture.as_ref().expect("changed texture").1, old);
}

fn render_layout_events(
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
fn layout_primary_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
fn layout_pressed_key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}
