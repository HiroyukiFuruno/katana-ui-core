use super::*;

pub(super) fn render_overlay_frame(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    projection: &TabStripProjection,
    input: egui::RawInput,
) -> Result<Option<TabStripPaintPlan>, TabStripRetainedError> {
    let mut result = None;
    let mut output = context.run_ui(input, |ui| {
        result = Some(state.render_overlay(ui, projection));
    });
    output.textures_delta.clear();
    result.expect("overlay frame should execute")
}
