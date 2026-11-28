use super::{CommandChromeScriptError, ScriptSequence};
use crate::visual::command_chrome_fixture::search_fixture;
use crate::visual::command_chrome_surface::command_chrome_surface_fixture;
use katana_ui_core::molecule::command_chrome::{SearchControlIconSlot, SearchControlIcons};
use katana_ui_core::render_model::UiIconProps;

#[test]
fn secondary_outside_dismissal_rejects_a_sequence_without_a_saved_target()
-> Result<(), CommandChromeScriptError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut fixture = command_chrome_surface_fixture(true);
    let mut sequence = ScriptSequence::new(&context, &mut fixture)?;

    let error = sequence
        .dismiss_secondary_outside()
        .err()
        .ok_or_else(|| CommandChromeScriptError::message("missing target must fail"))?;

    assert_eq!(
        "secondary navigation did not retain outside target",
        error.to_string()
    );
    Ok(())
}

#[test]
fn new_propagates_an_invalid_search_icon_raster_error() -> Result<(), CommandChromeScriptError> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut fixture = command_chrome_surface_fixture(false);
    fixture.search = search_fixture(false).icons(SearchControlIcons::default().icon(
        SearchControlIconSlot::MatchCase,
        UiIconProps::new("not valid svg"),
    ));

    let error = ScriptSequence::new(&context, &mut fixture)
        .err()
        .ok_or_else(|| {
            CommandChromeScriptError::message(
                "an invalid public search icon must fail the initial frame",
            )
        })?;

    assert!(
        error
            .to_string()
            .contains("command chrome SVG raster failed")
    );
    assert!(error.to_string().contains("InvalidSvg"));
    Ok(())
}
