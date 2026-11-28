use super::super::command_chrome_interaction::publish_button_accesskit;
use super::super::command_chrome_presentation::split_rects;
use super::super::command_chrome_types::RenderedAction;
use crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass;
use crate::molecule::command_chrome::{CommandChromeAction, CommandChromeDropdownTrigger};
use crate::render_model::UiRect;

pub(super) struct ActionResponses {
    pub(super) bounds: UiRect,
    pub(super) primary_bounds: UiRect,
    pub(super) secondary_rect: Option<egui::Rect>,
    pub(super) primary_response: egui::Response,
    pub(super) secondary_response: Option<egui::Response>,
}
impl ActionResponses {
    pub(super) fn allocate(
        ui: &mut egui::Ui,
        action: &CommandChromeAction,
        rendered: &RenderedAction,
    ) -> Self {
        let size = egui::vec2(rendered.bounds.width as f32, rendered.bounds.height as f32);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let bounds = super::super::ui_rect(rect);
        let (primary_rect, secondary_rect) = split_rects(rect, action);
        let primary_response = ui.interact(
            primary_rect,
            response.id.with("kuc-command-chrome-primary"),
            egui::Sense::click(),
        );
        let secondary_response = secondary_rect.map(|secondary| {
            ui.interact(
                secondary,
                response.id.with("kuc-command-chrome-secondary"),
                egui::Sense::click(),
            )
        });
        let primary_bounds = super::super::ui_rect(primary_rect);
        Self {
            bounds,
            primary_bounds,
            secondary_rect,
            primary_response,
            secondary_response,
        }
    }
    pub(super) fn publish(
        &self,
        ui: &egui::Ui,
        action: &CommandChromeAction,
        target_class: AccessKitTargetClass,
    ) {
        let primary_class = if action.dropdown_model().is_some_and(|dropdown| {
            matches!(
                dropdown.trigger_model(),
                CommandChromeDropdownTrigger::Primary
            )
        }) {
            AccessKitTargetClass::DropdownTrigger
        } else {
            target_class
        };
        publish_button_accesskit(
            ui,
            self.primary_response.id,
            action,
            self.primary_bounds,
            primary_class,
        );
        if let (Some(response), Some(rect)) =
            (self.secondary_response.as_ref(), self.secondary_rect)
        {
            publish_button_accesskit(
                ui,
                response.id,
                action,
                super::super::ui_rect(rect),
                AccessKitTargetClass::DropdownTrigger,
            );
        }
    }
}
