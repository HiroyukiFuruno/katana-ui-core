use super::{
    ControlsFrame, NavigationPainter, PANEL_STRIP_HEIGHT, PreviewControlsOutput,
    PreviewControlsProjectionLease, PreviewPanelState, TextCommandSurfaceStyle,
    TextSurfacePaintPlan, activated, control, panel_bounds, ui_rect,
};

pub(in super::super) fn show(
    ui: &mut egui::Ui,
    bounds: egui::Rect,
    lease: &mut PreviewControlsProjectionLease,
    style: &TextCommandSurfaceStyle,
) -> Result<PreviewControlsOutput, String> {
    let mut frame = ControlsFrame::new(ui, bounds, lease, style);
    let hovered = frame.render_operations()?;
    frame.update_hover(hovered);
    frame.render_panel()?;
    frame.dismiss();
    Ok(frame.finish())
}

impl<'a> ControlsFrame<'a> {
    pub(super) fn new(
        ui: &'a mut egui::Ui,
        bounds: egui::Rect,
        lease: &'a mut PreviewControlsProjectionLease,
        style: &'a TextCommandSurfaceStyle,
    ) -> Self {
        let id = ui.make_persistent_id("kuc.preview.controls.state");
        let state = ui
            .ctx()
            .data_mut(|data| data.get_temp::<PreviewPanelState>(id))
            .unwrap_or_default();
        let output = PreviewControlsOutput {
            plan: TextSurfacePaintPlan {
                surface_bounds: ui_rect(bounds),
                viewport_bounds: ui_rect(bounds),
                operations: Vec::new(),
            },
            submissions: Vec::new(),
        };
        let toolbar = egui::Rect::from_min_size(
            bounds.min,
            egui::vec2(bounds.width(), PANEL_STRIP_HEIGHT.min(bounds.height())),
        );
        let panel_bounds = panel_bounds(bounds);
        Self {
            ui,
            lease,
            style,
            state,
            output,
            id,
            toolbar,
            panel_bounds,
        }
    }

    pub(super) fn render_operations(&mut self) -> Result<Option<String>, String> {
        let operations = self
            .lease
            .operations
            .iter()
            .filter(|operation| operation.enabled)
            .cloned()
            .collect::<Vec<_>>();
        if operations.is_empty() {
            self.state.close();
            return Ok(None);
        }
        NavigationPainter::background(
            self.ui,
            &mut self.output.plan,
            self.toolbar,
            self.style.text_paint.background_rgba,
        );
        let width = self.toolbar.width() / operations.len() as f32;
        let mut hovered = None;
        for (index, operation) in operations.iter().enumerate() {
            if let Some(key) = self.render_operation(operation, index, width)? {
                hovered = Some(key);
            }
        }
        Ok(hovered)
    }

    pub(super) fn render_operation(
        &mut self,
        operation: &super::super::PreviewOperation,
        index: usize,
        width: f32,
    ) -> Result<Option<String>, String> {
        let rect = egui::Rect::from_min_size(
            self.toolbar.min + egui::vec2(index as f32 * width, 0.0),
            egui::vec2(width, self.toolbar.height()),
        );
        let response = control(
            self.ui,
            rect,
            ("operation", &operation.key, self.lease.identity),
            &operation.accessibility_label,
        );
        let pointer_inside = self.ui.rect_contains_pointer(rect);
        let hovered = (response.enabled()
            && (response.hovered() || pointer_inside)
            && operation.target.is_none())
        .then(|| operation.key.clone());
        if activated(self.ui, &response) {
            if let Some(target) = &operation.target {
                self.output
                    .submissions
                    .push(self.lease.port.submit(target.clone()));
            } else if self.state.open_key.as_ref() == Some(&operation.key)
                && self.state.panel.state().pinned
            {
                self.state.close();
            } else {
                self.state.open(operation.key.clone(), true);
            }
        }
        self.lease.painter.label(
            self.ui,
            &mut self.output.plan,
            rect,
            &format!("{} {}", operation.icon, operation.label),
            self.style,
        )?;
        Ok(hovered)
    }

    pub(super) fn update_hover(&mut self, hovered: Option<String>) {
        let inside_panel =
            self.state.open_key.is_some() && self.ui.rect_contains_pointer(self.panel_bounds);
        if let Some(delay) = self.state.hover(
            hovered,
            inside_panel,
            self.ui.input(|input| input.time),
            self.lease.hover_delay_ms,
        ) {
            self.ui.ctx().request_repaint_after(delay);
        }
        if self.state.open_key.as_ref().is_some_and(|key| {
            !self
                .lease
                .operations
                .iter()
                .any(|operation| operation.enabled && &operation.key == key)
        }) {
            self.state.close();
        }
    }

    pub(super) fn finish(self) -> PreviewControlsOutput {
        self.ui
            .ctx()
            .data_mut(|data| data.insert_temp(self.id, self.state));
        self.output
    }
}
