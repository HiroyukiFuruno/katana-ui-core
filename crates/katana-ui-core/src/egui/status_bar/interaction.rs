use super::adapter::EguiStatusBarAdapter;
use super::render::SegmentSnapshot;
use super::types::EguiStatusBarOutput;
use crate::molecule::{StatusBar, StatusBarAction};

impl EguiStatusBarAdapter {
    pub(super) fn interact_with_segment(
        &self,
        ui: &mut egui::Ui,
        bounds: egui::Rect,
        segment: &SegmentSnapshot,
    ) -> egui::Response {
        let sense = if segment.interactive {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        ui.interact(bounds, self.id.with(&segment.id), sense)
    }

    pub(super) fn dispatch_segment_activation(
        &self,
        ui: &egui::Ui,
        bounds: egui::Rect,
        segment: &SegmentSnapshot,
        response: &egui::Response,
        status: &mut StatusBar,
        out: &mut EguiStatusBarOutput,
    ) {
        if !segment.interactive || !segment_activation_requested(ui, bounds, response) {
            return;
        }
        out.events
            .extend(status.apply_action(&StatusBarAction::PressSegment {
                id: segment.id.clone(),
            }));
    }

    pub(super) fn track_segment_tooltip(
        &mut self,
        segment: &SegmentSnapshot,
        response: &egui::Response,
        status: &mut StatusBar,
        out: &mut EguiStatusBarOutput,
    ) {
        let Some(tooltip) = segment.tooltip.as_deref() else {
            return;
        };
        response.clone().on_hover_text(tooltip);
        if response.hovered() && self.last_tooltip_segment.as_deref() != Some(&segment.id) {
            out.events
                .extend(status.apply_action(&StatusBarAction::ShowTooltip {
                    id: segment.id.clone(),
                }));
            self.last_tooltip_segment = Some(segment.id.clone());
        }
    }
}

fn segment_activation_requested(
    ui: &egui::Ui,
    bounds: egui::Rect,
    response: &egui::Response,
) -> bool {
    if !response.enabled() {
        return false;
    }
    let response_has_focus = response.has_focus();
    let (pointer_within_bounds, accesskit_activation, keyboard_activation) = ui.input(|input| {
        (
            input
                .pointer
                .interact_pos()
                .is_some_and(|position| bounds.contains(position)),
            input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click),
            response_has_focus
                && (input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)),
        )
    });
    (response.clicked() && pointer_within_bounds) || accesskit_activation || keyboard_activation
}
