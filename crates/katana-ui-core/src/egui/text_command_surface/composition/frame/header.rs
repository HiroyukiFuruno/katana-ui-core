use super::{
    CompositionFrame, EguiTextCommandSurface, EguiTextCommandSurfaceAdapter,
    EguiTextCommandSurfaceError, TextCommandSurfaceStyle,
};

impl<'a> CompositionFrame<'a> {
    pub fn header(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        self.tab_strip = self
            .mounts
            .tab_strip
            .take()
            .map(|state| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.tab_strip_rect));
                state.show(&mut child)
            })
            .transpose()?;
        self.children.source_address = surface
            .source_address
            .as_mut()
            .map(|strip| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.source_address_rect));
                let output = adapter.source_address.show(&mut child, strip)?;
                let paint_plan = adapter.source_address.required_paint_plan()?;
                Ok::<_, EguiTextCommandSurfaceError>(
                    super::super::super::types::SourceAddressRootOutput { output, paint_plan },
                )
            })
            .transpose()?;
        self.children.toolbar = surface
            .toolbar
            .as_mut()
            .map(|toolbar| {
                adapter.show_in(ui, self.layout.toolbar_rect, |child, chrome| {
                    chrome.show_toolbar(child, toolbar, &style.chrome_raster, &style.chrome_paint)
                })
            })
            .transpose()?;
        Ok(())
    }

    pub fn footer(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        self.children.preview = self
            .preview_rect
            .take()
            .map(|(rect, viewport)| {
                super::super::super::editor_viewport_render::render_preview(
                    ui,
                    rect,
                    viewport,
                    &mut adapter.preview_texture,
                    &mut adapter.preview_painter,
                    style,
                    style.text_paint.background_rgba,
                )
                .map_err(EguiTextCommandSurfaceError::Preview)
            })
            .transpose()?;
        self.children.diagnostics_list = self
            .mounts
            .diagnostics_list
            .take()
            .map(|diagnostics| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.diagnostics_rect));
                adapter.diagnostics_list.show(&mut child, diagnostics)
            })
            .transpose()?;
        self.children.status_bar = self
            .mounts
            .status_bar
            .take()
            .map(|status| {
                let mut child =
                    ui.new_child(egui::UiBuilder::new().max_rect(self.layout.status_rect));
                adapter.status_bar.show(&mut child, status)
            })
            .transpose()?;
        Ok(())
    }
}
