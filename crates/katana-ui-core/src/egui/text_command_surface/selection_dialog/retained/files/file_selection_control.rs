use super::{
    FileSelectionProjection, SelectionDialogEvent, SelectionDialogOperation,
    SelectionDialogRetainedState, TextCommandSurfaceStyle, TextSurfacePaintOperation, activated,
};

impl SelectionDialogRetainedState {
    pub(super) fn file_selection_control(
        &mut self,
        ui: &mut egui::Ui,
        files: &FileSelectionProjection,
        allowed: bool,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let selected = files.items.iter().find(|item| {
            self.selected.as_ref() == Some(&item.target) && item.selectable && !item.disabled
        });
        let label = self.lease.controls.select.clone();
        let response = self.painter.label(
            ui,
            &label,
            "kuc.dialog.file.select",
            allowed && selected.is_some(),
            true,
            false,
            style,
            operations,
        )?;
        if allowed
            && self.lease.open
            && activated(ui, &response)
            && let Some(item) = selected
        {
            self.event(
                events,
                SelectionDialogOperation::FileSelected {
                    target: item.target.clone(),
                },
            );
            self.lease.open = false;
        }
        Ok(())
    }
}
