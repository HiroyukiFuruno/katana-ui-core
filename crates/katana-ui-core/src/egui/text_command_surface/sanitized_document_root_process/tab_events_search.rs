use super::{
    Cell, EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError,
    EguiTextCommandSurfaceRootOutput, PlatformTextRasterConfig, PlatformTextRasterResources, Rc,
    SanitizedDocumentRootInput, SanitizedDocumentRootProcess, SanitizedDocumentRootProcessError,
    SanitizedTabProjectionAdapter, SanitizedTabProjectionClosedEvent, SanitizedTabProjectionFrame,
    resolve_style, sanitized_document_root_surface,
};

impl SanitizedDocumentRootProcess {
    pub(in super::super) fn new(input: SanitizedDocumentRootInput) -> Result<Self, String> {
        let revision = input.revision;
        let mut input = input;
        let (surface, presentation) = sanitized_document_root_surface::from_input(&input);
        let search_projection = input.search_projection.take();
        let identity = input.identity.stable_fingerprint();
        let mut root = EguiTextCommandSurfaceRoot::with_text_raster_resources(
            identity,
            surface,
            PlatformTextRasterResources::new(PlatformTextRasterConfig::default()),
        );
        let _ = root.synchronize_presentation(presentation);
        let style = resolve_style(input.style).map_err(render_style_error)?;
        let tab_adapter =
            SanitizedTabProjectionAdapter::from_projection(input.tab_projection.as_ref());
        Ok(Self {
            input,
            root,
            style,
            tab_adapter,
            tab_frame: None,
            tab_rendered: false,
            generation: Rc::new(Cell::new(revision)),
            search_projection,
        })
    }

    /// Synchronizes one complete host snapshot using the retained identity/revision policy.
    pub(in super::super) fn synchronize(
        &mut self,
        input: SanitizedDocumentRootInput,
    ) -> Result<bool, SanitizedDocumentRootProcessError> {
        if !self.input.identity.same_identity(&input.identity) {
            return Err(SanitizedDocumentRootProcessError::IdentityChanged);
        }
        if input.revision < self.input.revision {
            return Err(SanitizedDocumentRootProcessError::StaleRevision {
                current: self.input.revision,
                received: input.revision,
            });
        }
        if input.revision == self.input.revision {
            if input.snapshot != self.input.snapshot
                || input.readonly != self.input.readonly
                || input.style != self.input.style
                || !input.same_command_projection_as(&self.input)
                || !input.same_search_projection_as(&self.input)
                || !input.same_context_projection_as(&self.input)
                || !input.same_tab_projection_as(&self.input)
            {
                return Err(SanitizedDocumentRootProcessError::RevisionConflict {
                    revision: input.revision,
                });
            }
            return Ok(false);
        }

        let mut input = input;
        let presentation = sanitized_document_root_surface::presentation_from_input(&input);
        let search_projection = input.search_projection.take();
        let changed = self.root.synchronize_presentation(presentation);
        self.style = resolve_style(input.style).map_err(SanitizedDocumentRootProcessError::from)?;
        self.tab_adapter
            .replace_projection(input.tab_projection.as_ref());
        self.tab_frame = None;
        self.tab_rendered = false;
        self.generation.set(input.revision);
        self.input = input;
        self.search_projection = search_projection;
        Ok(changed)
    }

    /// Shows the retained KUC root exactly once for the caller's frame.
    pub(in super::super) fn show(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<EguiTextCommandSurfaceRootOutput, EguiTextCommandSurfaceRootError> {
        let mut tab_frame = None;
        let output = ui
            .vertical(|ui| {
                let frame = self.tab_adapter.show(ui);
                self.tab_rendered = frame.has_render_facts();
                tab_frame = Some(frame);
                self.root.show(ui, &self.style)
            })
            .inner?;
        self.tab_frame = tab_frame;
        Ok(output)
    }

    pub(crate) fn take_tab_closed_events(&mut self) -> Vec<SanitizedTabProjectionClosedEvent> {
        self.tab_frame
            .take()
            .map(SanitizedTabProjectionFrame::into_closed_events)
            .unwrap_or_default()
    }

    pub(in super::super) fn route_search_events(
        &self,
        events: &[crate::molecule::command_chrome::CommandChromeSearchEvent],
        revision: u64,
        root_identity_fingerprint: &str,
    ) -> Result<
        Vec<super::super::sanitized_search_event::SanitizedSearchEventTransport>,
        super::super::sanitized_search_projection::SanitizedSearchCapabilityRejection,
    > {
        self.search_projection.as_ref().map_or_else(
            || Ok(Vec::new()),
            |projection| {
                super::super::sanitized_search_event::route_search_events(
                    Some(projection),
                    events,
                    revision,
                    root_identity_fingerprint,
                )
            },
        )
    }

    #[cfg(test)]
    pub(in super::super) fn search_options(
        &self,
    ) -> Option<crate::molecule::structured::SearchOptions> {
        self.search_projection.as_ref().map(|projection| {
            super::super::sanitized_search_projection_adapter::SanitizedSearchPresentation::from(
                projection,
            )
            .value
            .options
        })
    }

    #[cfg(test)]
    pub(in super::super) fn tab_rects(&self) -> &[(String, egui::Rect)] {
        self.tab_frame
            .as_ref()
            .map_or(&[], |frame| frame.boundary_facts().tab_rects)
    }

    #[cfg(test)]
    pub(in super::super) fn tab_close_rects(&self) -> &[(String, egui::Rect)] {
        self.tab_frame
            .as_ref()
            .map_or(&[], |frame| frame.boundary_facts().close_rects)
    }
}

impl From<super::super::super::types::EguiTextCommandSurfaceError>
    for SanitizedDocumentRootProcessError
{
    fn from(value: super::super::super::types::EguiTextCommandSurfaceError) -> Self {
        Self::Style(value.to_string())
    }
}

pub(in super::super) fn render_style_error(
    error: super::super::super::types::EguiTextCommandSurfaceError,
) -> String {
    error.to_string()
}
