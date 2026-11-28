//! Required paint-plan contracts for each visible child.
use super::{
    EguiTextCommandSurfaceArtifactError as Error, EguiTextCommandSurfaceChild as Child,
    EguiTextCommandSurfaceOutput,
};
use crate::egui::artifact_compositor::ArtifactPaintPlanRef;

impl EguiTextCommandSurfaceOutput {
    pub(super) fn required_child_plan(
        &self,
        child: &Child,
    ) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        match child {
            Child::SelectionDialog => self.required_selection_dialog_plan(),
            Child::TabStrip => self.required_tab_strip_plan(),
            Child::SourceAddress => self.required_source_address_plan(),
            Child::Preview => self.required_preview_plan(),
            Child::Toolbar => self.required_toolbar_plan(),
            Child::Search => self.required_search_plan(),
            Child::StatusBar => self.required_status_bar_plan(),
            Child::DiagnosticsList => self.required_diagnostics_list_plan(),
            Child::Text => Ok(ArtifactPaintPlanRef::TextSurface(
                &self.text.artifact.paint_plan,
            )),
            Child::TabStripOverlay => self.required_tab_overlay_plan(),
            Child::Floating => self.required_floating_plan(),
            Child::ContextMenu => self.required_context_plan(),
        }
    }
    fn required_selection_dialog_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.selection_dialog
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::TextSurface(&value.paint_plan))
            .ok_or(Error::MissingSelectionDialog)
    }
    fn required_tab_strip_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.tab_strip
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::TabStrip(&value.paint_plan))
            .ok_or(Error::MissingTabStrip)
    }
    fn required_source_address_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.source_address
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::SourceAddress(&value.paint_plan))
            .ok_or(Error::MissingSourceAddress)
    }
    fn required_preview_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.preview
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::TextSurface(&value.paint_plan))
            .ok_or(Error::MissingPreview)
    }
    fn required_toolbar_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.toolbar
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::CommandChrome(&value.artifact.paint_plan))
            .ok_or(Error::MissingToolbar)
    }
    fn required_search_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.search
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::CommandChrome(&value.artifact.paint_plan))
            .ok_or(Error::MissingSearch)
    }
    fn required_status_bar_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.status_bar
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::StatusBar(&value.paint_plan))
            .ok_or(Error::MissingStatusBar)
    }
    fn required_diagnostics_list_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.diagnostics_list
            .as_ref()
            .map(|value| ArtifactPaintPlanRef::DiagnosticsList(&value.paint_plan))
            .ok_or(Error::MissingDiagnosticsList)
    }
    fn required_tab_overlay_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.tab_strip
            .as_ref()
            .ok_or(Error::MissingTabStrip)?
            .overlay_paint_plan
            .as_ref()
            .map(ArtifactPaintPlanRef::TabStrip)
            .ok_or(Error::MissingTabStripOverlay)
    }
    fn required_floating_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.floating
            .as_ref()
            .ok_or(Error::MissingFloating)?
            .artifact
            .as_ref()
            .map(|artifact| ArtifactPaintPlanRef::CommandChrome(&artifact.paint_plan))
            .ok_or(Error::MissingFloatingPaintPlan)
    }
    fn required_context_plan(&self) -> Result<ArtifactPaintPlanRef<'_>, Error> {
        self.context_menu
            .as_ref()
            .ok_or(Error::MissingContextMenu)?
            .artifact
            .as_ref()
            .map(|artifact| ArtifactPaintPlanRef::ContextMenu(&artifact.paint_plan))
            .ok_or(Error::MissingContextMenuPaintPlan)
    }
}
