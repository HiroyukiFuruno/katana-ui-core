use super::navigation_paint::{NavigationPainter, ui_rect};
use super::navigation_projection::NavigationSubmission;
use super::preview_controls_projection::PreviewControlsProjectionLease;
use super::preview_controls_state::{PANEL_STRIP_HEIGHT, PreviewPanelState, panel_bounds};
use super::preview_outline_render::OutlineRender;
use super::types::TextCommandSurfaceStyle;
use crate::egui::text_surface::TextSurfacePaintPlan;
use crate::molecule::CollapsiblePanelAction;
pub(super) struct PreviewControlsOutput {
    pub(super) plan: TextSurfacePaintPlan,
    pub(super) submissions: Vec<NavigationSubmission>,
}

pub(super) fn show(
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

struct ControlsFrame<'a> {
    ui: &'a mut egui::Ui,
    lease: &'a mut PreviewControlsProjectionLease,
    style: &'a TextCommandSurfaceStyle,
    state: PreviewPanelState,
    output: PreviewControlsOutput,
    id: egui::Id,
    toolbar: egui::Rect,
    panel_bounds: egui::Rect,
}

impl<'a> ControlsFrame<'a> {
    fn new(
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

    fn render_operations(&mut self) -> Result<Option<String>, String> {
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

    fn render_operation(
        &mut self,
        operation: &super::PreviewOperation,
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

    fn update_hover(&mut self, hovered: Option<String>) {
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

    fn render_panel(&mut self) -> Result<(), String> {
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

    fn render_pin(&mut self, key: &str, bounds: egui::Rect) -> Result<(), String> {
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

    fn dismiss(&mut self) {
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

    fn finish(self) -> PreviewControlsOutput {
        self.ui
            .ctx()
            .data_mut(|data| data.insert_temp(self.id, self.state));
        self.output
    }
}

fn control(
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

#[cfg(test)]
#[path = "preview_controls_render_tests.rs"]
mod tests;
fn activated(ui: &egui::Ui, response: &egui::Response) -> bool {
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
