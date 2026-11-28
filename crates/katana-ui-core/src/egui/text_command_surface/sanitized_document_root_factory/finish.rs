use super::super::sanitized_command_event::route_command_events;
use super::super::sanitized_context_event::route_context_menu_events;
use super::{
    SanitizedDocumentRoot, SanitizedDocumentRootFactoryError, SanitizedDocumentRootFrame,
    SanitizedDocumentRootRecord,
};
use std::cell::RefCell;

impl SanitizedDocumentRoot {
    pub(super) fn finish_output(
        &mut self,
        output: super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Result<SanitizedDocumentRootFrame, SanitizedDocumentRootFactoryError> {
        let record = SanitizedDocumentRootRecord::from_output(self.process.input.revision, &output);
        #[cfg(test)]
        let command_action_rects = Self::command_rectangles(&output);
        #[cfg(test)]
        let floating_action_rects = Self::floating_rectangles(&output);
        #[cfg(test)]
        let tab_rects = self.process.tab_rects().to_vec();
        #[cfg(test)]
        let tab_close_rects = self.process.tab_close_rects().to_vec();
        let tab_closed_events = self.process.take_tab_closed_events();
        let search_events = self.detach_search(&output)?;
        let command_events = self.detach_commands(&output)?;
        let context_menu_events = self.detach_context(&output)?;
        Ok(SanitizedDocumentRootFrame {
            output,
            record,
            tab_closed_events: RefCell::new(Some(tab_closed_events)),
            search_events: RefCell::new(Some(search_events)),
            command_events: RefCell::new(Some(command_events)),
            context_menu_events: RefCell::new(Some(context_menu_events)),
            generation: self.process.generation.get(),
            current_generation: self.process.generation.clone(),
            #[cfg(test)]
            tab_rects,
            #[cfg(test)]
            tab_close_rects,
            #[cfg(test)]
            command_action_rects,
            #[cfg(test)]
            floating_action_rects,
        })
    }
    fn detach_search(
        &self,
        output: &super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Result<
        Vec<super::super::sanitized_search_event::SanitizedSearchEventTransport>,
        SanitizedDocumentRootFactoryError,
    > {
        let raw_search_events =
            output
                .events()
                .detach_search_events_exclusively()
                .map_err(|error| {
                    SanitizedDocumentRootFactoryError::Render(format!(
                        "search event detach failed: {error:?}"
                    ))
                })?;
        let search_events = self
            .process
            .route_search_events(
                &raw_search_events,
                self.process.input.revision,
                &self.process.input.identity.stable_fingerprint(),
            )
            .map_err(SanitizedDocumentRootFactoryError::SearchCapability)?;
        Ok(search_events)
    }

    fn detach_commands(
        &self,
        output: &super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Result<
        Vec<super::super::sanitized_command_event::SanitizedCommandActivationTransport>,
        SanitizedDocumentRootFactoryError,
    > {
        let (raw_command_events, raw_floating_events) =
            output.events().detach_command_events().map_err(|error| {
                SanitizedDocumentRootFactoryError::Render(format!(
                    "command event detach failed: {error:?}"
                ))
            })?;
        let command_events = route_command_events(
            self.process.input.command_projection.as_ref(),
            self.process.input.floating_command_projection.as_ref(),
            &raw_command_events,
            &raw_floating_events,
            self.process.input.revision,
            &self.process.input.identity.stable_fingerprint(),
        )
        .map_err(SanitizedDocumentRootFactoryError::CommandCapability)?;
        Ok(command_events)
    }

    fn detach_context(
        &self,
        output: &super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Result<
        Vec<super::super::sanitized_context_event::SanitizedContextMenuActivationTransport>,
        SanitizedDocumentRootFactoryError,
    > {
        let raw_context_events = output
            .events()
            .detach_context_menu_events()
            .map_err(|error| {
                SanitizedDocumentRootFactoryError::Render(format!(
                    "context menu event detach failed: {error:?}"
                ))
            })?;
        let context_menu_events = route_context_menu_events(
            self.process.input.context_projection.as_ref(),
            &raw_context_events,
            self.process.input.revision,
            &self.process.input.identity.stable_fingerprint(),
        )
        .map_err(SanitizedDocumentRootFactoryError::ContextMenuCapability)?;
        Ok(context_menu_events)
    }

    #[cfg(test)]
    fn command_rectangles(
        output: &super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Vec<(
        crate::render_model::UiRect,
        Option<crate::render_model::UiRect>,
    )> {
        output
            .toolbar_record
            .as_ref()
            .map_or_else(Vec::new, |toolbar| {
                toolbar
                    .actions
                    .iter()
                    .map(|action| (action.bounds, action.secondary_trigger_bounds))
                    .collect()
            })
    }

    #[cfg(test)]
    fn floating_rectangles(
        output: &super::super::super::root::EguiTextCommandSurfaceRootOutput,
    ) -> Vec<crate::render_model::UiRect> {
        output
            .floating
            .as_ref()
            .and_then(|floating| floating.record.as_ref())
            .map_or_else(Vec::new, |floating| {
                floating
                    .toolbar
                    .actions
                    .iter()
                    .map(|action| action.bounds)
                    .collect()
            })
    }
}
