use super::super::command_chrome_dropdown::{self, dropdown_layout};
use super::super::command_chrome_paint::ActionPaintSource;
use super::super::command_chrome_types::{
    CommandChromeRasterStyle, EguiCommandChromeActionFrame, EguiCommandChromeAdapter,
    EguiCommandChromeError, RenderedAction,
};
use super::frame::ToolbarFrame;
use super::response::ActionResponses;
use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeToolbar, CommandChromeToolbarAction,
};

impl ToolbarFrame {
    pub(super) fn prepare_dropdown(
        &mut self,
        adapter: &mut EguiCommandChromeAdapter,
        ui: &egui::Ui,
        toolbar: &mut CommandChromeToolbar,
        action: &CommandChromeAction,
        response: &ActionResponses,
        raster_style: &CommandChromeRasterStyle,
    ) -> Result<(), EguiCommandChromeError> {
        if let Some(dropdown) = action.dropdown_model() {
            let trigger_bounds = if matches!(
                dropdown.trigger_model(),
                crate::molecule::command_chrome::CommandChromeDropdownTrigger::SplitSecondary
            ) {
                response
                    .secondary_rect
                    .map(super::super::ui_rect)
                    .unwrap_or(response.primary_bounds)
            } else {
                response.primary_bounds
            };
            let (layout, rendered_dropdown) =
                dropdown_layout(adapter, ui, trigger_bounds, dropdown, raster_style)?;
            self.prepared_dropdowns
                .push((action.id().as_str().to_owned(), rendered_dropdown));
            self.events.extend(toolbar.apply_action(
                CommandChromeToolbarAction::update_dropdown_layout(action.id().clone(), layout),
            ));
        }
        Ok(())
    }

    pub(super) fn activate_action(
        &mut self,
        ui: &egui::Ui,
        toolbar: &mut CommandChromeToolbar,
        action: &CommandChromeAction,
        response: &ActionResponses,
    ) {
        let dropdown_keyboard_activation = toolbar.open_dropdown_model().is_some()
            && command_chrome_dropdown::keyboard_dropdown_activation(ui);
        if response.primary_response.clicked()
            && !dropdown_keyboard_activation
            && !action.disabled_model()
        {
            self.pointer_activation_consumed = true;
            response.primary_response.request_focus();
            self.events.extend(
                toolbar.apply_action(CommandChromeToolbarAction::activate(action.id().clone())),
            );
        }
        self.primary_focus_targets.push((
            action.id().as_str().to_owned(),
            response.primary_response.clone(),
        ));
        if response
            .secondary_response
            .as_ref()
            .is_some_and(egui::Response::clicked)
            && !action.disabled_model()
        {
            self.events.extend(toolbar.apply_action(
                CommandChromeToolbarAction::open_split_dropdown(action.id().clone()),
            ));
        }
    }

    pub(super) fn record_action(
        &mut self,
        action: &CommandChromeAction,
        response: &ActionResponses,
        rendered: RenderedAction,
    ) {
        self.frames.push(EguiCommandChromeActionFrame {
            action_id: action.id().as_str().to_string(),
            bounds: response.bounds,
            secondary_trigger_bounds: response.secondary_rect.map(super::super::ui_rect),
            primary_dropdown_trigger: action.dropdown_model().is_some_and(|dropdown| {
                matches!(
                    dropdown.trigger_model(),
                    crate::molecule::command_chrome::CommandChromeDropdownTrigger::Primary
                )
            }),
            icon_raster_identity: rendered.icon_identity.clone(),
            label_raster_identity: rendered.label_identity.clone(),
            disabled: action.disabled_model(),
        });
        self.paint_sources.push(ActionPaintSource::new(
            response.primary_bounds,
            response.secondary_rect.map(super::super::ui_rect),
            response.primary_response.hovered(),
            response
                .secondary_response
                .as_ref()
                .is_some_and(egui::Response::hovered),
            action.disabled_model(),
            rendered,
        ));
    }
}
