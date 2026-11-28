use super::KucGlobalActionsRenderer;
use crate::egui::text_command_surface::{
    KucGlobalAction, KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
    TextCommandSurfaceStyle,
};
use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig, PlatformTextRasterError};
use std::sync::Arc;

#[test]
fn opened_menu_propagates_an_empty_action_label_raster_error() {
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut renderer = KucGlobalActionsRenderer::new(catalog, config).expect("renderer");
    renderer.open = true;
    let projection = KucGlobalActionsProjection::new("Actions").action(KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"empty-action"),
        "",
        KucGlobalShortcut::new(egui::Key::A, egui::Modifiers::COMMAND),
    ));
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    let mut result = None;
    let bounds = egui::Rect::from_min_size(egui::pos2(8.0, 8.0), egui::vec2(240.0, 28.0));
    let canvas = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 180.0));

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(renderer.show(
            ui,
            "global-render-error",
            bounds,
            canvas,
            &projection,
            true,
            &style.chrome_raster,
            &style.chrome_paint,
        ));
    });
    output.textures_delta.clear();

    assert!(matches!(
        result.expect("frame"),
        Err(PlatformTextRasterError::EmptyText)
    ));
}

#[test]
fn opened_menu_renders_trigger_and_entry_paint_operations() {
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut renderer = KucGlobalActionsRenderer::new(catalog, config).expect("renderer");
    renderer.open = true;
    let projection = KucGlobalActionsProjection::new("Actions").action(KucGlobalAction::new(
        KucGlobalActionTarget::from_opaque_bytes(b"entry"),
        "Entry",
        KucGlobalShortcut::new(egui::Key::A, egui::Modifiers::COMMAND),
    ));
    let style = TextCommandSurfaceStyle::standard().expect("style");
    let context = egui::Context::default();
    let bounds = egui::Rect::from_min_size(egui::pos2(8.0, 8.0), egui::vec2(240.0, 28.0));
    let canvas = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 180.0));
    let mut result = None;

    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(canvas),
            ..Default::default()
        },
        |ui| {
            result = Some(renderer.show(
                ui,
                "opened-menu",
                bounds,
                canvas,
                &projection,
                true,
                &style.chrome_raster,
                &style.chrome_paint,
            ));
        },
    );
    output.textures_delta.clear();
    let (events, plan) = result.expect("frame").expect("rendered menu");

    assert!(events.is_empty());
    assert!(renderer.is_open());
    assert_eq!(plan.operations.len(), 4);
}
