//! Wheel and accessibility scrolling for the current diagnostics viewport.
use super::super::accessibility::DiagnosticsAccessibility;
use super::EguiDiagnosticsListAdapter;
use super::frame::DiagnosticsFrame;

impl EguiDiagnosticsListAdapter {
    pub(super) fn process_scroll(&mut self, ui: &mut egui::Ui, frame: &DiagnosticsFrame) {
        self.scroll_y = self.scroll_y.clamp(0.0, frame.max_scroll_y);
        let scroll_id = self.id.with("viewport");
        let has_accesskit_scroll_down = ui.input(|input| {
            input.has_accesskit_action_request(scroll_id, egui::accesskit::Action::ScrollDown)
        });
        let has_accesskit_scroll_up = ui.input(|input| {
            input.has_accesskit_action_request(scroll_id, egui::accesskit::Action::ScrollUp)
        });
        let scroll_response = ui.interact(frame.viewport, scroll_id, egui::Sense::hover());
        let viewport_is_hovered = ui.is_enabled()
            && scroll_response.enabled()
            && (scroll_response.hovered() || ui.rect_contains_pointer(scroll_response.rect));
        DiagnosticsAccessibility::publish_scroll_accessibility(
            ui,
            scroll_response.id,
            frame.viewport,
            frame.max_scroll_y > 0.0 && ui.is_enabled() && scroll_response.enabled(),
        );
        let scroll_delta = if viewport_is_hovered {
            ui.input(|input| {
                input
                    .raw
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::MouseWheel { delta, .. } => Some(delta.y),
                        _ => None,
                    })
                    .sum::<f32>()
            })
        } else {
            0.0
        };
        if scroll_delta != 0.0 {
            self.scroll_y = (self.scroll_y - scroll_delta).clamp(0.0, frame.max_scroll_y);
        }
        if ui.is_enabled() && scroll_response.enabled() && has_accesskit_scroll_down {
            self.scroll_y =
                (self.scroll_y + frame.style.accessibility_scroll_step).min(frame.max_scroll_y);
        }
        if ui.is_enabled() && scroll_response.enabled() && has_accesskit_scroll_up {
            self.scroll_y = (self.scroll_y - frame.style.accessibility_scroll_step).max(0.0);
        }
    }
}
