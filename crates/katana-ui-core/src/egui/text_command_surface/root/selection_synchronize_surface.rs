use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    EguiTextCommandSurfaceRoot, PlatformTextRasterConfig, PlatformTextRasterResources,
    navigation_discard_replay,
};

impl EguiTextCommandSurfaceRoot {
    #[cfg(any(test, feature = "storybook-artifacts"))]
    pub(crate) fn reopen_search_for_artifact(&mut self) -> bool {
        if self.surface.search.is_none() || !self.surface.search_closed_by_interaction {
            return false;
        }
        self.surface.search_closed_by_interaction = false;
        true
    }

    pub(crate) fn synchronize_selection_dialog(
        &mut self,
        lease: super::super::SelectionDialogProjectionLease,
    ) -> Result<bool, super::super::SelectionDialogProjectionError> {
        if let Some(dialog) = self.selection_dialog.as_mut() {
            return dialog.synchronize(lease);
        }
        self.selection_dialog = Some(
            super::super::selection_dialog::SelectionDialogRetainedState::new(
                lease,
                &self.adapter.text_raster_resources,
            ),
        );
        Ok(true)
    }

    pub(crate) const fn selection_frame_serial(&self) -> u64 {
        self.frame_serial
    }

    pub(crate) fn selection_surface(&self) -> &crate::text_surface::TextSurface {
        &self.surface.text
    }

    pub(crate) fn restore_selection_surface(
        &mut self,
        value: &crate::text_surface::TextSurfaceUiSelection,
    ) {
        /* WHY: 正当な選択復元と同時に内部フォーカスを戻し、hostによるegui状態の再構築を不要にする。 */
        let _ = self
            .surface
            .text
            .apply_action(crate::text_surface::TextSurfaceAction::SetFocus(true));
        self.adapter.text.request_focus_for_next_frame(true);
        self.surface.text.restore_ui_selection(value);
        self.global_generation
            .set(self.global_generation.get().saturating_add(1));
        self.state_revision = self.state_revision.saturating_add(1);
    }

    pub(crate) fn evidence_catalog(&self) -> &crate::text_raster::PlatformFontCatalog {
        &self.adapter.catalog
    }

    /// Creates a root with an identity derived from the retained text state id.
    pub fn new(surface: EguiTextCommandSurface) -> Result<Self, EguiTextCommandSurfaceError> {
        let identity = format!(
            "kuc.text-command-root/{}",
            surface.text().state().text_area.state_id.as_str()
        );
        Self::with_identity(identity, surface)
    }

    /// Creates a root with a caller-provided opaque, stable identity.
    pub fn with_identity(
        identity: impl Into<String>,
        surface: EguiTextCommandSurface,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        Ok(Self::with_text_raster_resources(
            identity,
            surface,
            PlatformTextRasterResources::new(PlatformTextRasterConfig::default()),
        ))
    }

    /// Creates a root whose retained text children use one catalog policy.
    pub fn with_text_raster_config(
        identity: impl Into<String>,
        surface: EguiTextCommandSurface,
        config: PlatformTextRasterConfig,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        Ok(Self::with_text_raster_resources(
            identity,
            surface,
            PlatformTextRasterResources::new(config),
        ))
    }

    pub(crate) fn with_text_raster_resources(
        identity: impl Into<String>,
        surface: EguiTextCommandSurface,
        resources: PlatformTextRasterResources,
    ) -> Self {
        Self {
            selection_dialog: None,
            surface,
            adapter: EguiTextCommandSurfaceAdapter::with_resources(resources),
            identity: identity.into(),
            state_revision: 0,
            frame_serial: 0,
            source_address_submission_port: None,
            tab_strip: None,
            status_bar: None,
            diagnostics_list: None,
            editor_viewport: None,
            breadcrumb: None,
            global_actions: None,
            navigation_discard_replay: navigation_discard_replay::NavigationDiscardReplay::default(
            ),
            global_generation: std::rc::Rc::new(std::cell::Cell::new(0)),
            global_document_focus: None,
            global_ime_composing: false,
            global_renderer: None,
            ordered_history: None,
            ordered_history_deliveries: Vec::new(),
            ordered_history_selection_root: std::sync::Arc::new(()),
            ordered_history_selection_visible: true,
        }
    }

    /// Synchronizes generic controlled presentation without exposing child models.
    pub fn synchronize_presentation(
        &mut self,
        presentation: super::super::types::EguiTextCommandSurfacePresentation,
    ) -> bool {
        let changed = self.surface.synchronize_presentation(presentation);
        if changed {
            self.state_revision = self.state_revision.saturating_add(1);
        }
        changed
    }
}
