use super::{
    TabStripProposal, TabStripProposalOperation, TabStripRetainedError, TabStripRetainedState,
    publish_labeled_button_accesskit,
};

impl TabStripRetainedState {
    pub(super) fn primary_drag_released(ui: &egui::Ui) -> bool {
        ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    }
                )
            })
        })
    }

    pub(crate) fn suspend_interaction(&mut self) -> Result<(), TabStripRetainedError> {
        if let Some(mut drag) = self.drag.take()
            && let Err(error) =
                self.forward_drag_terminal(&mut drag, TabStripProposalOperation::CancelDrag)
        {
            self.drag = Some(drag);
            return Err(error);
        }
        self.group_drag = None;
        self.drag_release_pending = false;
        self.group_drag_release_pending = false;
        self.overlay_input.primary_press = None;
        Ok(())
    }

    pub(super) fn publish_response_accesskit(&self, ui: &egui::Ui, response_id: egui::Id) {
        let Some((bounds, label, disabled)) = self.routes.route_for_response(response_id) else {
            return;
        };
        publish_labeled_button_accesskit(
            ui,
            response_id,
            label,
            disabled,
            *bounds,
            "tab-strip-control",
            crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass::TabStripControl,
        );
    }

    pub(super) fn forward_response_activation(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
    ) -> Result<bool, TabStripRetainedError> {
        if self.response_is_activated(ui, response) {
            self.forward_response_route(response.id)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn response_is_activated(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
    ) -> bool {
        if !response.enabled() {
            if self.overlay_input.primary_press == Some(response.id) {
                self.overlay_input.primary_press = None;
            }
            return false;
        }
        let pointer_owns_response = ui.rect_contains_pointer(response.rect);
        let primary_pressed =
            primary_button_event_for_response(ui, response, pointer_owns_response, true);
        if primary_pressed {
            self.overlay_input.primary_press = Some(response.id);
        }
        let primary_released =
            primary_button_event_for_response(ui, response, pointer_owns_response, false);
        let primary_released_anywhere = ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    }
                )
            })
        });
        let captured_pointer = primary_released
            && self.overlay_input.primary_press == Some(response.id)
            && response.rect.contains(
                ui.input(|input| input.pointer.latest_pos())
                    .unwrap_or(response.rect.center()),
            );
        if primary_released_anywhere && self.overlay_input.primary_press == Some(response.id) {
            self.overlay_input.primary_press = None;
        }
        let pointer = pointer_owns_response && (response.clicked() || captured_pointer);
        if pointer {
            response.request_focus();
        }
        let accesskit = ui.input(|input| {
            input.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
        });
        let keyboard = response.has_focus()
            && ui.input(|input| {
                input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
            });
        (pointer || accesskit || keyboard)
            && self.routes.response_is_known(response.id)
            && !self.routes.response_is_disabled(response.id)
    }

    pub(super) fn forward_response_route(
        &mut self,
        response_id: egui::Id,
    ) -> Result<(), TabStripRetainedError> {
        let (correlation, operation) = self
            .routes
            .proposal_for_response(response_id)
            .ok_or(TabStripRetainedError::MissingRoute)?;
        let origin = self
            .routes
            .origin_for_response(response_id)
            .ok_or(TabStripRetainedError::MissingRoute)?;
        self.forward_proposal_with_origin(correlation, operation, origin)
    }

    pub(super) fn forward_proposal(
        &mut self,
        correlation: super::tab_strip_projection_lease::TabStripCorrelation,
        operation: super::tab_strip_proposal_port::TabStripProposalOperation,
    ) -> Result<(), TabStripRetainedError> {
        self.forward_proposal_with_origin(
            correlation,
            operation,
            super::tab_strip_proposal_port::TabStripProposalOrigin::TabBody,
        )
    }

    pub(super) fn forward_proposal_with_origin(
        &mut self,
        correlation: super::tab_strip_projection_lease::TabStripCorrelation,
        operation: super::tab_strip_proposal_port::TabStripProposalOperation,
        origin: super::tab_strip_proposal_port::TabStripProposalOrigin,
    ) -> Result<(), TabStripRetainedError> {
        self.next_nonce = self.next_nonce.saturating_add(1);
        let proposal =
            TabStripProposal::new(self.next_nonce, correlation, operation).with_origin(origin);
        self.port
            .as_mut()
            .ok_or(TabStripRetainedError::MissingPort)?
            .forward_once(proposal)
            .map_err(TabStripRetainedError::Port)
    }
}

fn primary_button_event_for_response(
    ui: &egui::Ui,
    response: &egui::Response,
    pointer_owns_response: bool,
    pressed: bool,
) -> bool {
    ui.input(|input| {
        pointer_owns_response && input.events.iter().any(|event| {
            matches!(event, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: event_pressed, .. } if *event_pressed == pressed && response.rect.contains(*pos))
        })
    })
}

#[cfg(test)]
#[path = "interaction_tests.rs"]
mod tests;
