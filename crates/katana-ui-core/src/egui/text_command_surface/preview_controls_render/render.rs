use super::{
    CollapsiblePanelAction, ControlsFrame, NavigationPainter, OutlineRender, PANEL_STRIP_HEIGHT,
};

impl<'a> ControlsFrame<'a> {
    pub(super) fn render_panel(&mut self) -> Result<(), String> {
        let operation = self
            .state
            .open_key
            .as_ref()
            .and_then(|key| {
                self.lease
                    .operations
                    .iter()
                    .find(|operation| &operation.key == key)
            })
            .cloned();
        let Some(operation) = operation else {
            return Ok(());
        };
        NavigationPainter::background(
            self.ui,
            &mut self.output.plan,
            self.panel_bounds,
            self.style.text_paint.background_rgba,
        );
        let pin_bounds = egui::Rect::from_min_size(
            self.panel_bounds.min,
            egui::vec2(
                self.panel_bounds.width(),
                PANEL_STRIP_HEIGHT.min(self.panel_bounds.height()),
            ),
        );
        self.render_pin(&operation.key, pin_bounds)?;
        let outline_bounds = egui::Rect::from_min_max(
            egui::pos2(self.panel_bounds.left(), pin_bounds.bottom()),
            self.panel_bounds.max,
        );
        let submissions = OutlineRender {
            ui: self.ui,
            painter: &mut self.lease.painter,
            plan: &mut self.output.plan,
            style: self.style,
            port: &self.lease.port,
            generation: self.lease.identity,
            namespace: &operation.key,
            current: self.lease.current.as_ref(),
        }
        .show(&operation.outline, &mut self.state, outline_bounds)?;
        self.output.submissions.extend(submissions);
        Ok(())
    }

    pub(super) fn render_pin(&mut self, key: &str, bounds: egui::Rect) -> Result<(), String> {
        let label = if self.state.panel.state().pinned {
            "固定解除"
        } else {
            "固定"
        };
        let response = control(self.ui, bounds, ("pin", key, self.lease.identity), label);
        if activated(self.ui, &response) {
            self.state
                .panel
                .apply_action(if self.state.panel.state().pinned {
                    CollapsiblePanelAction::Unpin
                } else {
                    CollapsiblePanelAction::Pin
                });
        }
        self.lease
            .painter
            .label(self.ui, &mut self.output.plan, bounds, label, self.style)
    }

    pub(super) fn dismiss(&mut self) {
        let escape = self.state.open_key.is_some()
            && self
                .ui
                .input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let outside = self.state.open_key.is_some()
            && self.ui.input(|input| {
                input.pointer.primary_pressed()
                    && input.pointer.interact_pos().is_some_and(|point| {
                        !self.toolbar.contains(point) && !self.panel_bounds.contains(point)
                    })
            });
        if escape || outside {
            self.state.close();
        }
    }
}

pub(super) fn control(
    ui: &egui::Ui,
    bounds: egui::Rect,
    identity: (&str, &str, u64),
    label: &str,
) -> egui::Response {
    let response = ui.interact(
        bounds,
        ui.make_persistent_id(("kuc.preview.control", identity)),
        egui::Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    response
}

pub(super) fn activated(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.enabled()
        && (response.clicked()
            || ui.input(|input| {
                input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
            })
            || (response.has_focus()
                && ui.input_mut(|input| {
                    input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        || input.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                })))
}
