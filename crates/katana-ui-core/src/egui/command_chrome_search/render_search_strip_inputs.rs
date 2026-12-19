use super::{
    CommandChromeSearchStrip, EguiCommandChromeAdapter, EguiCommandChromeError,
    EguiCommandChromeSearchStyle, SearchInputState, SearchStripRender, SearchSurfaceState,
    query_input_policy, show_controls, show_input,
};

impl EguiCommandChromeAdapter {
    pub(super) fn render_search_strip_inputs(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut CommandChromeSearchStrip,
        raster_style: &super::super::command_chrome_types::CommandChromeRasterStyle,
        search_style: &EguiCommandChromeSearchStyle,
        surfaces: &mut SearchSurfaceState,
        input_state: SearchInputState,
        available_width: f32,
    ) -> Result<SearchStripRender, EguiCommandChromeError> {
        ui.allocate_ui_with_layout(
            egui::vec2(available_width, ui.available_height()),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = search_style.gap_px as f32;
                ui.spacing_mut().item_spacing.y = search_style.gap_px as f32;
                ui.horizontal_wrapped(|ui| -> Result<_, EguiCommandChromeError> {
                    let query = show_input(
                        ui,
                        &mut self.text_surface_adapter,
                        &mut surfaces.query,
                        search_style,
                        &query_input_policy(),
                    )?;
                    let replace = input_state
                        .replace_visible
                        .then(|| {
                            let replace_policy = input_state.replace_policy();
                            show_input(
                                ui,
                                &mut self.text_surface_adapter,
                                &mut surfaces.replace,
                                search_style,
                                &replace_policy,
                            )
                        })
                        .transpose()?;
                    let (controls, events, control_paint_sources) =
                        show_controls(self, ui, strip, raster_style, search_style)?;
                    Ok((query, replace, controls, events, control_paint_sources))
                })
                .inner
            },
        )
        .inner
        .map(SearchStripRender::from_tuple)
    }
}
