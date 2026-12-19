use super::*;

use crate::render_model::UiImageSurfaceProps;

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

#[path = "editor_viewport_render_inline_tests/real_split_layout.rs"]
mod real_split_layout;
use real_split_layout::lease;
