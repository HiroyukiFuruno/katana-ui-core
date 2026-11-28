use super::super::EguiCommandChromeFrameRecord;
use super::super::command_chrome_artifact::CommandChromeArtifactFrame;
use super::super::command_chrome_dropdown::DropdownPresentation;
use super::super::command_chrome_dropdown_render::RenderedDropdownItem;
use super::super::command_chrome_interaction::keyboard_events;
use super::super::command_chrome_paint::{ActionPaintSource, build_toolbar_paint_plan};
use super::super::command_chrome_types::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeActionFrame,
    EguiCommandChromeAdapter, EguiCommandChromeDrawLayer, EguiCommandChromeError,
    EguiCommandChromeOutput, RenderedAction,
};
use super::response::ActionResponses;
use crate::egui::text_command_surface::accesskit_evidence::AccessKitTargetClass;
use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeToolbar, CommandChromeToolbarEvent,
};
use crate::render_model::UiRect;

#[derive(Default)]
pub(super) struct ToolbarFrame {
    pub(super) frames: Vec<EguiCommandChromeActionFrame>,
    pub(super) events: Vec<CommandChromeToolbarEvent>,
    pub(super) toolbar_has_focus: bool,
    pub(super) pointer_activation_consumed: bool,
    pub(super) paint_sources: Vec<ActionPaintSource>,
    pub(super) primary_focus_targets: Vec<(String, egui::Response)>,
    pub(super) prepared_dropdowns: Vec<(String, Vec<RenderedDropdownItem>)>,
}
impl ToolbarFrame {
    pub(super) fn render_action(
        &mut self,
        adapter: &mut EguiCommandChromeAdapter,
        ui: &mut egui::Ui,
        toolbar: &mut CommandChromeToolbar,
        action: &CommandChromeAction,
        rendered: RenderedAction,
        raster_style: &CommandChromeRasterStyle,
        target_class: AccessKitTargetClass,
    ) -> Result<(), EguiCommandChromeError> {
        let response = ActionResponses::allocate(ui, action, &rendered);
        self.toolbar_has_focus |= response.primary_response.has_focus()
            || response
                .secondary_response
                .as_ref()
                .is_some_and(egui::Response::has_focus);
        response.publish(ui, action, target_class);
        self.prepare_dropdown(adapter, ui, toolbar, action, &response, raster_style)?;
        self.activate_action(ui, toolbar, action, &response);
        self.record_action(action, &response, rendered);
        Ok(())
    }
    pub(super) fn apply_keyboard(&mut self, ui: &egui::Ui, toolbar: &mut CommandChromeToolbar) {
        if self.toolbar_has_focus || toolbar.open_dropdown_model().is_some() {
            self.events.extend(keyboard_events(
                ui,
                toolbar,
                self.pointer_activation_consumed,
            ));
        }
        if let Some(action_id) = super::super::dropdown_focus_return_target(&self.events)
            && let Some((_, response)) = self
                .primary_focus_targets
                .iter()
                .find(|(candidate, _)| candidate == action_id)
        {
            response.request_focus();
        }
    }
    pub(super) fn finish(
        self,
        toolbar: &CommandChromeToolbar,
        bounds: UiRect,
        dropdown: Option<DropdownPresentation>,
        paint_style: &CommandChromePaintStyle,
    ) -> EguiCommandChromeOutput {
        let record = EguiCommandChromeFrameRecord {
            bounds,
            actions: self.frames,
            dropdown: dropdown.as_ref().map(|value| value.record.clone()),
            hidden_item_ids: if dropdown.is_none() {
                toolbar
                    .actions()
                    .iter()
                    .filter_map(|action| action.dropdown_model())
                    .flat_map(|dropdown| dropdown.items().iter())
                    .map(|item| item.id().as_str().to_owned())
                    .collect()
            } else {
                Vec::new()
            },
            focused_action_id: toolbar
                .focused_action_id_model()
                .map(|id| id.as_str().to_string()),
            layers: vec![
                EguiCommandChromeDrawLayer::ActionFill,
                EguiCommandChromeDrawLayer::IconTexture,
                EguiCommandChromeDrawLayer::TextTexture,
                EguiCommandChromeDrawLayer::FocusRing,
            ],
        };
        let paint_plan =
            build_toolbar_paint_plan(&record, &self.paint_sources, dropdown.as_ref(), paint_style);
        let artifact =
            CommandChromeArtifactFrame::new(record.clone(), paint_plan, self.events.clone());
        EguiCommandChromeOutput {
            record,
            events: self.events,
            artifact,
        }
    }
}
