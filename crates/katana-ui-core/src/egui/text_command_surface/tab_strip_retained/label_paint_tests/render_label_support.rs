use super::*;

pub(super) fn render_label_once(
    context: &egui::Context,
    state: &mut TabStripRetainedState,
    text: &str,
    bounds: egui::Rect,
    pending: &mut bool,
) -> (
    egui::FullOutput,
    Vec<crate::egui::text_command_surface::tab_strip_retained::TabStripPaintOperation>,
) {
    let label = TabStripText::new(text);
    let mut operations = Vec::new();
    let output = context.run_ui(egui::RawInput::default(), |ui| {
        state
            .render_label(
                ui,
                &mut operations,
                TabStripLabelRenderRequest {
                    text: &label,
                    path: "stable-tab-path".to_owned(),
                    x: 0.0,
                    bounds,
                    active: false,
                    active_reveal_pending: pending,
                    interaction: TabStripLabelInteraction { route_path: None },
                    draggable: false,
                    background_color: None,
                    marker_color: None,
                },
            )
            .expect("label should render");
    });
    (output, operations)
}
