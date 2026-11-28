use super::super::context_menu_presentation;
use super::{pointer_anchor, run_combined_frame};
use crate::visual::text_surface_fixture;
use katana_ui_core::egui::context_menu::EguiContextMenuAdapter;
use katana_ui_core::egui::text_surface::EguiTextSurfaceAdapter;
use katana_ui_core::text_surface::TextSurface;

#[test]
fn actual_egui_frames_produce_pointer_anchor_and_menu_output()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut text_adapter = EguiTextSurfaceAdapter::default();
    let mut text_surface = text_surface_fixture::text_surface_fixture();
    let anchor = pointer_anchor(&context, &mut text_adapter, &mut text_surface)?;
    let mut menu_adapter = EguiContextMenuAdapter::new(
        katana_ui_core::text_raster::PlatformTextRasterConfig::default(),
    )?;
    menu_adapter.synchronize_presentation(context_menu_presentation());
    menu_adapter.request_open(anchor);

    let (text, menu, mut output) = run_combined_frame(
        &context,
        &mut text_adapter,
        &mut text_surface,
        &mut menu_adapter,
        Vec::new(),
    )?;
    output.textures_delta.clear();

    assert!(text.record.frame.surface_bounds.width > 0);
    assert!(menu.record.is_some());
    Ok(())
}

#[test]
fn pointer_anchor_reports_an_error_when_the_actual_release_is_outside_the_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiTextSurfaceAdapter::default();
    let mut props = text_surface_fixture::text_surface_fixture().props().clone();
    props.viewport.width = 128;
    let mut surface = TextSurface::new(props);

    let error = pointer_anchor(&context, &mut adapter, &mut surface)
        .err()
        .ok_or_else(|| {
            std::io::Error::other("an outside release must not publish a pointer context target")
        })?;

    assert_eq!(
        "actual secondary-click did not produce an anchor",
        error.to_string()
    );
    Ok(())
}
