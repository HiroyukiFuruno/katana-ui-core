use super::{
    CompositionFrame, CompositionMounts, CompositionPresence, EguiTextCommandSurface,
    EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError, EguiTextCommandSurfaceOutput,
    EguiTextSurfaceOutput, OrderedKeyboardInput, RootChildOutputs, TextCommandSurfaceStyle,
    TextSurfaceEvent,
};

impl<'a> CompositionFrame<'a> {
    pub fn begin(
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        mut mounts: CompositionMounts<'a>,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        validate_mounts(surface)?;
        super::super::super::accesskit_evidence::begin_frame(ui.ctx());
        super::super::begin_metrics_frame(adapter, ui.ctx().pixels_per_point())?;
        let layout = adapter.measure_composition(
            ui,
            surface,
            style,
            CompositionPresence {
                tab_strip: mounts.tab_strip.is_some(),
                status_bar: mounts.status_bar.is_some(),
                diagnostics_height: mounts.diagnostics_list.as_deref().map_or(
                    0.0,
                    crate::egui::diagnostics_list::EguiDiagnosticsListAdapter::preferred_height,
                ),
            },
        )?;
        let (text_rect, preview_rect) = if let Some(viewport) = mounts.editor_viewport.take() {
            let split =
                super::super::super::editor_viewport_render::layout(ui, layout.body_rect, viewport);
            (split.document, Some((split.preview, viewport)))
        } else {
            (layout.body_rect, None)
        };
        Ok(Self {
            layout,
            mounts,
            text_rect,
            preview_rect,
            tab_strip: None,
            children: empty_children(),
        })
    }

    pub fn body(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        style: &TextCommandSurfaceStyle,
        ordered: Option<&mut dyn OrderedKeyboardInput>,
    ) -> Result<EguiTextSurfaceOutput, EguiTextCommandSurfaceError> {
        self.consume_preview_scroll(ui);
        let (search, suppress_enter) = adapter.show_search_before_document(
            ui,
            surface,
            style,
            self.layout.search_rect,
            self.layout.search_visible,
        )?;
        self.children.search = search;
        adapter
            .text
            .set_pointer_exclusion_bounds(adapter.chrome.floating_pointer_exclusions().to_vec());
        let context_menu_open = adapter
            .context_menu
            .as_ref()
            .is_some_and(crate::egui::context_menu::EguiContextMenuAdapter::is_open);
        let text = adapter.show_text_in(
            ui,
            self.text_rect,
            &mut surface.text,
            style,
            context_menu_open,
            suppress_enter,
            ordered,
        )?;
        if text
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::SelectionChanged { .. }))
        {
            adapter.closed_selection = None;
        }
        Ok(text)
    }

    pub(super) fn consume_preview_scroll(&self, ui: &egui::Ui) {
        let pointer_over_preview = self
            .preview_rect
            .as_ref()
            .is_some_and(|(rect, _)| ui.is_enabled() && ui.rect_contains_pointer(*rect));
        if pointer_over_preview {
            ui.input_mut(|input| input.smooth_scroll_delta = egui::Vec2::ZERO);
        }
    }

    pub fn overlays(
        &mut self,
        adapter: &mut EguiTextCommandSurfaceAdapter,
        ui: &mut egui::Ui,
        surface: &mut EguiTextCommandSurface,
        text: &EguiTextSurfaceOutput,
        style: &TextCommandSurfaceStyle,
    ) -> Result<(), EguiTextCommandSurfaceError> {
        let (floating, context_menu) = adapter.show_overlays(ui, surface, text, style)?;
        self.children.floating = floating;
        self.children.context_menu = context_menu;
        Ok(())
    }

    pub fn finish(
        mut self,
        ui: &mut egui::Ui,
        text: EguiTextSurfaceOutput,
    ) -> EguiTextCommandSurfaceOutput {
        ui.allocate_rect(self.layout.root, egui::Sense::hover());
        let accesskit = super::super::super::accesskit_evidence::finish_frame(ui.ctx());
        self.children.accesskit_evidence = accesskit.entries;
        self.children.accesskit_text_input_nodes = accesskit.text_input_nodes;
        super::super::helpers::finish_root_output(
            super::super::ui_rect(self.layout.root),
            text,
            self.children,
            self.tab_strip,
        )
    }
}

pub(super) fn empty_children() -> RootChildOutputs {
    RootChildOutputs {
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
        source_address: None,
        accesskit_evidence: Vec::new(),
        accesskit_text_input_nodes: Vec::new(),
        ordered_artifacts: Vec::new(),
        status_bar: None,
        diagnostics_list: None,
        preview: None,
    }
}

pub(super) fn validate_mounts(
    surface: &EguiTextCommandSurface,
) -> Result<(), EguiTextCommandSurfaceError> {
    if let (Some(primary), Some(floating)) = (
        surface.primary_command_family(),
        surface.floating_command_family(),
    ) && primary == floating
    {
        return Err(EguiTextCommandSurfaceError::DuplicateCommandFamilyMount {
            family: primary.clone(),
        });
    }
    Ok(())
}
