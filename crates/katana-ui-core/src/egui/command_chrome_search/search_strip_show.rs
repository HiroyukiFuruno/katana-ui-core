use super::{
    CommandChromeSearchStrip, EguiCommandChromeAdapter, EguiCommandChromeError,
    EguiCommandChromeSearchArtifactFrame, EguiCommandChromeSearchOutput,
    EguiCommandChromeSearchStyle, EguiTextSurfaceInputPolicy, EguiTextSurfaceKey, ReplaceMode,
    SearchInputState, SearchStripRender, SearchSurfaceState, build_search_paint_plan,
    paint_command_chrome, raw_input_has_ime_event, raw_input_has_plain_enter, search_events,
    search_record,
};

impl EguiCommandChromeAdapter {
    pub fn show_search_strip(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut CommandChromeSearchStrip,
        raster_style: &super::super::command_chrome_types::CommandChromeRasterStyle,
        paint_style: &super::super::command_chrome_types::CommandChromePaintStyle,
        search_style: &EguiCommandChromeSearchStyle,
        document_text_input_focused: bool,
    ) -> Result<EguiCommandChromeSearchOutput, EguiCommandChromeError> {
        self.show_search_strip_with_width(
            ui,
            strip,
            raster_style,
            paint_style,
            search_style,
            document_text_input_focused,
            ui.available_width(),
        )
    }

    pub(crate) fn show_search_strip_with_width(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut CommandChromeSearchStrip,
        raster_style: &super::super::command_chrome_types::CommandChromeRasterStyle,
        paint_style: &super::super::command_chrome_types::CommandChromePaintStyle,
        search_style: &EguiCommandChromeSearchStyle,
        document_text_input_focused: bool,
        available_width: f32,
    ) -> Result<EguiCommandChromeSearchOutput, EguiCommandChromeError> {
        let mut surfaces = self
            .search_surfaces
            .take()
            .unwrap_or_else(|| SearchSurfaceState::new(strip, search_style));
        surfaces.synchronize(strip, search_style);
        let result = self.show_search_strip_with_surfaces(
            ui,
            strip,
            raster_style,
            paint_style,
            search_style,
            document_text_input_focused,
            available_width,
            &mut surfaces,
        );
        self.search_surfaces = Some(surfaces);
        result
    }

    pub(super) fn show_search_strip_with_surfaces(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut CommandChromeSearchStrip,
        raster_style: &super::super::command_chrome_types::CommandChromeRasterStyle,
        paint_style: &super::super::command_chrome_types::CommandChromePaintStyle,
        search_style: &EguiCommandChromeSearchStyle,
        document_text_input_focused: bool,
        available_width: f32,
        surfaces: &mut SearchSurfaceState,
    ) -> Result<EguiCommandChromeSearchOutput, EguiCommandChromeError> {
        let start = ui.cursor().min;
        let input_state = SearchInputState::from_ui(ui, strip, surfaces);
        let rendered = self.render_search_strip_inputs(
            ui,
            strip,
            raster_style,
            search_style,
            surfaces,
            input_state,
            available_width,
        )?;
        self.finish_search_strip(
            ui,
            strip,
            paint_style,
            document_text_input_focused,
            surfaces,
            start,
            input_state,
            rendered,
        )
    }

    pub(super) fn finish_search_strip(
        &mut self,
        ui: &mut egui::Ui,
        strip: &mut CommandChromeSearchStrip,
        paint_style: &super::super::command_chrome_types::CommandChromePaintStyle,
        document_text_input_focused: bool,
        surfaces: &SearchSurfaceState,
        start: egui::Pos2,
        input_state: SearchInputState,
        rendered: SearchStripRender,
    ) -> Result<EguiCommandChromeSearchOutput, EguiCommandChromeError> {
        let (events, text_events) = search_events(
            ui,
            strip,
            surfaces,
            document_text_input_focused,
            input_state,
            &rendered,
        );
        let record = search_record(start, surfaces, &rendered);
        let paint_plan = build_search_paint_plan(
            &record,
            &rendered.query.artifact.paint_plan,
            rendered
                .replace
                .as_ref()
                .map(|output| &output.artifact.paint_plan),
            &rendered.control_paint_sources,
            paint_style,
        );
        let artifact = EguiCommandChromeSearchArtifactFrame::new(
            record.clone(),
            paint_plan,
            events.clone(),
            text_events.clone(),
        );
        paint_command_chrome(ui, &mut self.textures, &artifact.paint_plan);
        Ok(EguiCommandChromeSearchOutput {
            record,
            events,
            text_events,
            artifact,
        })
    }
}

impl SearchInputState {
    pub(super) fn from_ui(
        ui: &egui::Ui,
        strip: &CommandChromeSearchStrip,
        surfaces: &SearchSurfaceState,
    ) -> Self {
        let raw_ime_event = raw_input_has_ime_event(ui);
        Self {
            replace_visible: strip.replace_mode_model() != ReplaceMode::Hidden,
            query_was_focused: surfaces.query.state().text_area.focused,
            replace_was_focused: surfaces.replace.state().text_area.focused,
            raw_ime_event,
            non_query_enter_navigation: strip.accepts_non_query_enter_navigation()
                && !raw_ime_event
                && raw_input_has_plain_enter(ui),
        }
    }

    pub(super) fn replace_policy(self) -> EguiTextSurfaceInputPolicy {
        let policy = EguiTextSurfaceInputPolicy::default().without_context_target();
        if self.non_query_enter_navigation && self.replace_was_focused {
            policy.suppress(EguiTextSurfaceKey::Enter)
        } else {
            policy
        }
    }
}
