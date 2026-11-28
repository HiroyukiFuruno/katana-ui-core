use super::{
    FileSelectionProjection, MAXIMUM_PANEL_WIDTH, RESERVED_CONTROL_HEIGHT, SCREEN_MARGIN,
    SelectionDialogEvent, SelectionDialogOperation, SelectionDialogOutput,
    SelectionDialogProjection, SelectionDialogRetainedState, TextCommandSurfaceStyle,
    TextSurfacePaintOperation, TextSurfacePaintPlan, activated, fill, rect,
};

impl SelectionDialogRetainedState {
    pub(crate) fn show(
        &mut self,
        context: &egui::Context,
        style: &TextCommandSurfaceStyle,
    ) -> Result<Option<SelectionDialogOutput>, String> {
        if !self.lease.open {
            return Ok(None);
        }
        let first = !self.mounted;
        if first {
            self.capture_restore_focus(context);
            self.mounted = true;
        }
        let mut operations = Vec::new();
        let mut events = Vec::new();
        let screen = context.content_rect();
        let id = egui::Id::unique(("kuc.selection-dialog", self.identity.as_str()));
        let measurement = self.initialize_modal_area(context, id, style);
        let (mut projection, close_operation) = self.take_projection_for_show();
        let response = egui::Modal::new(id).show(context, |ui| -> Result<(), String> {
            self.show_contents(
                ui,
                screen,
                &mut projection,
                first,
                &close_operation,
                style,
                &mut operations,
                &mut events,
            )
        });
        self.lease.projection = projection;
        self.modal_layer = Some(response.response.layer_id);
        let should_close = response.should_close();
        /* WHY: 計測失敗時も実stateの初期化と通常のエラー処理を維持し、どちらの失敗も返す。 */
        response.inner.and(measurement)?;
        Ok(Some(self.finish_dialog(
            context,
            response.response.rect,
            screen,
            should_close,
            close_operation,
            style,
            operations,
            events,
        )))
    }

    fn take_projection_for_show(
        &mut self,
    ) -> (SelectionDialogProjection, SelectionDialogOperation) {
        let close_operation = match &self.lease.projection {
            SelectionDialogProjection::File(_) => SelectionDialogOperation::Cancelled,
            SelectionDialogProjection::Search(_) => SelectionDialogOperation::Closed,
        };
        let projection = std::mem::replace(
            &mut self.lease.projection,
            SelectionDialogProjection::File(FileSelectionProjection {
                items: Vec::new(),
                failure: None,
            }),
        );
        (projection, close_operation)
    }

    pub(super) fn show_contents(
        &mut self,
        ui: &mut egui::Ui,
        screen: egui::Rect,
        projection: &mut SelectionDialogProjection,
        first: bool,
        close_operation: &SelectionDialogOperation,
        style: &TextCommandSurfaceStyle,
        operations: &mut Vec<TextSurfacePaintOperation>,
        events: &mut Vec<SelectionDialogEvent>,
    ) -> Result<(), String> {
        let title = self.lease.title.clone();
        ui.set_width((screen.width() - SCREEN_MARGIN).clamp(1.0, MAXIMUM_PANEL_WIDTH));
        self.painter.label(
            ui,
            &title,
            "kuc.dialog.title",
            true,
            false,
            false,
            style,
            operations,
        )?;
        egui::ScrollArea::vertical()
            .max_height((screen.height() - RESERVED_CONTROL_HEIGHT).max(SCREEN_MARGIN))
            .show(ui, |ui| match projection {
                SelectionDialogProjection::File(files) => {
                    self.files(ui, files, style, operations, events)
                }
                SelectionDialogProjection::Search(search) => {
                    self.search(ui, search, style, first, operations, events)
                }
            })
            .inner?;
        let cancel = self.lease.controls.cancel.clone();
        let response = self.painter.label(
            ui,
            &cancel,
            "kuc.dialog.cancel",
            true,
            true,
            false,
            style,
            operations,
        )?;
        if activated(ui, &response) {
            self.event(events, close_operation.clone());
            self.lease.open = false;
        }
        Ok(())
    }

    fn finish_dialog(
        &mut self,
        context: &egui::Context,
        modal_bounds: egui::Rect,
        screen: egui::Rect,
        should_close: bool,
        close_operation: SelectionDialogOperation,
        style: &TextCommandSurfaceStyle,
        mut operations: Vec<TextSurfacePaintOperation>,
        mut events: Vec<SelectionDialogEvent>,
    ) -> SelectionDialogOutput {
        if should_close && self.lease.open {
            self.event(&mut events, close_operation);
            self.lease.open = false;
        }
        if !self.lease.open
            && let Some(id) = self.restore_focus
        {
            context.memory_mut(|memory| memory.request_focus(id));
            context.request_repaint();
        }
        if !self.lease.open {
            self.history_traversal = None;
        }
        operations.insert(
            0,
            fill(modal_bounds, screen, style.text_paint.background_rgba),
        );
        operations.insert(0, fill(screen, screen, [0, 0, 0, 100]));
        SelectionDialogOutput {
            paint_plan: TextSurfacePaintPlan {
                surface_bounds: rect(screen),
                viewport_bounds: rect(screen),
                operations,
            },
            events,
        }
    }
}
