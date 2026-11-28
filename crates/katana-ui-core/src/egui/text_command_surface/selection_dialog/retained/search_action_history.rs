use super::{
    SearchResultMode, SelectionDialogEvent, SelectionDialogOperation, SelectionDialogRetainedState,
    TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn search_history_rows(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut SearchResultMode,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let mut deleted = None;
        for (index, row) in mode.history.iter().enumerate() {
            if self
                .select_search_history_row(ui, &target, row, allowed, style, operations, events)?
            {
                mode.query = row.label.clone();
            }
            if self
                .delete_search_history_row(ui, &target, row, allowed, style, operations, events)?
            {
                deleted = Some(index);
            }
        }
        if let Some(index) = deleted {
            self.history_traversal = None;
            mode.history.remove(index);
        }
        self.clear_search_history(ui, mode, allowed, style, operations, events)?;
        Ok(())
    }
    pub(super) fn search_history_heading(
        &mut self,
        ui: &mut egui::Ui,
        history_heading: Option<&str>,
        mode_key: &str,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
    ) -> Result<(), String> {
        if let Some(heading) = history_heading.filter(|heading| !heading.is_empty()) {
            self.painter.label(
                ui,
                heading,
                &format!("kuc.dialog.history.heading.{mode_key}"),
                true,
                false,
                false,
                style,
                operations,
            )?;
        }
        Ok(())
    }
    fn select_search_history_row(
        &mut self,
        ui: &mut egui::Ui,
        target: &super::KucDialogTarget,
        row: &super::super::search_model::SearchResultRow,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<bool, String> {
        let mode_key = target.interaction_key();
        let highlights = if row.snippet.is_none() {
            row.highlights.as_slice()
        } else {
            &[]
        };
        let response = self.painter.highlighted_button(
            ui,
            (&row.label, highlights),
            &format!(
                "kuc.dialog.history.{mode_key}.{}",
                row.target.interaction_key()
            ),
            allowed && !row.disabled,
            false,
            style,
            operations,
        )?;
        let selected = allowed && !row.disabled && activated(ui, &response);
        if selected {
            self.history_traversal = None;
            self.selected = None;
            self.event(
                events,
                SelectionDialogOperation::HistorySelected {
                    mode: target.clone(),
                    target: row.target.clone(),
                },
            );
        }
        Ok(selected)
    }

    fn delete_search_history_row(
        &mut self,
        ui: &mut egui::Ui,
        target: &super::KucDialogTarget,
        row: &super::super::search_model::SearchResultRow,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<bool, String> {
        let mode_key = target.interaction_key();
        let label = self.lease.controls.delete_history.clone();
        let response = self.painter.label(
            ui,
            &label,
            &format!(
                "kuc.dialog.history.delete.{mode_key}.{}",
                row.target.interaction_key()
            ),
            allowed,
            true,
            false,
            style,
            operations,
        )?;
        let deleted = allowed && activated(ui, &response);
        if deleted {
            self.event(
                events,
                SelectionDialogOperation::HistoryDeleted {
                    mode: target.clone(),
                    target: row.target.clone(),
                },
            );
        }
        Ok(deleted)
    }

    fn clear_search_history(
        &mut self,
        ui: &mut egui::Ui,
        mode: &mut SearchResultMode,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let target = mode.target.clone();
        let label = self.lease.controls.clear_history.clone();
        let response = self.painter.label(
            ui,
            &label,
            "kuc.dialog.history.clear",
            allowed && !mode.history.is_empty(),
            true,
            false,
            style,
            operations,
        )?;
        if allowed && !mode.history.is_empty() && activated(ui, &response) {
            self.history_traversal = None;
            mode.history.clear();
            self.event(
                events,
                SelectionDialogOperation::HistoryCleared {
                    mode: target.clone(),
                },
            );
        }
        Ok(())
    }
}
