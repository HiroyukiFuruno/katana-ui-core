use super::{
    SearchResultMode, SelectionDialogEvent, SelectionDialogOperation, SelectionDialogRetainedState,
    TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn search_result_rows(
        &mut self,
        ui: &mut egui::Ui,
        mode: &SearchResultMode,
        allowed: bool,
        keyboard_selected: Option<&super::KucDialogTarget>,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let mode_key = target.interaction_key();
        for row in &mode.results {
            let row_key = row.target.interaction_key();
            let enabled = allowed && !row.disabled;
            let selected = self.selected.as_ref() == Some(&row.target);
            let highlights = if row.snippet.is_none() {
                row.highlights.as_slice()
            } else {
                &[]
            };
            let response = self.painter.highlighted_button(
                ui,
                (&row.label, highlights),
                &format!("kuc.dialog.result.{mode_key}.{row_key}"),
                enabled,
                selected,
                style,
                operations,
            )?;
            if keyboard_selected == Some(&row.target) {
                response.scroll_to_me(Some(egui::Align::Center));
            }
            if enabled && activated(ui, &response) {
                self.selected = Some(row.target.clone());
                self.event(
                    events,
                    SelectionDialogOperation::ResultSelected {
                        mode: target.clone(),
                        target: row.target.clone(),
                    },
                );
            }
            self.search_result_supplement(ui, row, &mode_key, &row_key, style, operations)?;
        }
        Ok(())
    }
    pub(super) fn search_empty_label(
        &mut self,
        ui: &mut egui::Ui,
        mode: &SearchResultMode,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<(), String> {
        if mode.searched && mode.results.is_empty() {
            let label = self.lease.controls.empty.clone();
            self.painter.label(
                ui,
                &label,
                "kuc.dialog.empty",
                true,
                false,
                false,
                style,
                operations,
            )?;
        }
        Ok(())
    }
    fn search_result_supplement(
        &mut self,
        ui: &mut egui::Ui,
        row: &super::super::search_model::SearchResultRow,
        mode_key: &str,
        row_key: &str,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<(), String> {
        if let Some(label) = &row.auxiliary_label {
            self.painter.label(
                ui,
                label,
                &format!("kuc.dialog.auxiliary.{mode_key}.{row_key}"),
                true,
                false,
                false,
                style,
                operations,
            )?;
        }
        if let Some(snippet) = &row.snippet {
            self.painter.snippet(
                ui,
                (snippet, &row.highlights),
                &format!("kuc.dialog.snippet.{mode_key}.{row_key}"),
                style,
                operations,
            )?;
        }
        Ok(())
    }
}
