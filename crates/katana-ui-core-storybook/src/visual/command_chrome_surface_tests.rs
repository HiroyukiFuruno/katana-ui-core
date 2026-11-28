use super::{command_chrome_surface_fixture, show_command_chrome};
use crate::visual::command_chrome_fixture::search_fixture;
use katana_ui_core::egui::command_chrome::EguiCommandChromeError;
use katana_ui_core::molecule::command_chrome::{SearchControlIconSlot, SearchControlIcons};
use katana_ui_core::render_model::UiIconProps;
use katana_ui_core::svg_raster::UiSvgRasterError;

#[test]
fn surface_renders_the_search_strip_from_the_shared_fixture()
-> Result<(), Box<dyn std::error::Error>> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut fixture = command_chrome_surface_fixture(false);
    let mut result = None;

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(show_command_chrome(
            ui,
            &mut fixture.adapter,
            &mut fixture.toolbar,
            &mut fixture.floating,
            &mut fixture.search,
        ));
    });
    output.textures_delta.clear();
    let frame =
        result.ok_or_else(|| std::io::Error::other("egui must execute the surface closure"))??;

    assert!(frame.search.record.bounds.width > 0);
    Ok(())
}

#[test]
fn surface_propagates_an_invalid_search_icon_raster_error() -> Result<(), Box<dyn std::error::Error>>
{
    let context = egui::Context::default();
    let mut fixture = command_chrome_surface_fixture(false);
    fixture.search = search_fixture(false).icons(SearchControlIcons::default().icon(
        SearchControlIconSlot::MatchCase,
        UiIconProps::new("not valid svg"),
    ));
    let mut result = None;

    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(show_command_chrome(
            ui,
            &mut fixture.adapter,
            &mut fixture.toolbar,
            &mut fixture.floating,
            &mut fixture.search,
        ));
    });
    output.textures_delta.clear();
    let error = result
        .ok_or_else(|| std::io::Error::other("egui must execute the surface closure"))?
        .err()
        .ok_or_else(|| {
            std::io::Error::other("an invalid public search icon must fail the search strip")
        })?;

    assert!(matches!(
        error,
        EguiCommandChromeError::Svg(UiSvgRasterError::InvalidSvg(_))
    ));
    Ok(())
}
