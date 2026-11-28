use super::*;

#[test]
fn empty_dialog_title_propagates_raster_error_without_consuming_projection() {
    let lease = SelectionDialogProjectionLease::new(
        1,
        "",
        controls(),
        SelectionDialogProjection::File(FileSelectionProjection {
            items: Vec::new(),
            failure: None,
        }),
    )
    .expect("empty title is valid");
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(lease, &resources);
    let before = state.lease.projection.clone();
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let mut result = None;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        result = Some(state.show(ui.ctx(), &style));
    });
    output.textures_delta.clear();
    assert!(result.expect("dialog was shown").is_err());
    assert_eq!(state.lease.projection, before);
    assert!(state.lease.open);
}
