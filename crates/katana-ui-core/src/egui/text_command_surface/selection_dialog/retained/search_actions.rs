use super::{
    SearchQueryArrowKeyPolicy, SearchResultMode, SelectionDialogEvent,
    SelectionDialogRetainedState, TextCommandSurfaceStyle, TextSurfacePaintOperation,
};

impl SelectionDialogRetainedState {
    pub(super) fn search_actions(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut SearchResultMode,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let allowed = !self.lease.disabled && !self.lease.readonly;
        let target = mode.target.clone();
        let mode_key = target.interaction_key();
        let history_heading = self
            .lease
            .search_mode_presentation_for(&target)
            .history_heading;
        let (_, query_focused, composition_active, ime_event) =
            self.search_submission(ui, mode, allowed, style, operations, events)?;
        let candidates = mode
            .results
            .iter()
            .filter(|item| !item.disabled)
            .map(|item| item.target.clone())
            .collect::<Vec<_>>();
        self.search_history_heading(ui, history_heading.as_deref(), &mode_key, style, operations)?;
        let history_lane =
            query_focused && self.lease.arrow_policy(&target) == SearchQueryArrowKeyPolicy::History;
        let keyboard_selected = if composition_active || ime_event || history_lane {
            None
        } else {
            self.navigate_rows(ui, &candidates, allowed)
        };
        self.search_history_rows(ui, mode, allowed, style, operations, events)?;
        self.search_result_rows(
            ui,
            mode,
            allowed,
            keyboard_selected.as_ref(),
            style,
            operations,
            events,
        )?;
        self.search_empty_label(ui, mode, style, operations)?;
        Ok(())
    }
}
