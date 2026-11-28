use super::super::super::navigation_projection::NavigationPortError;
use super::super::super::source_address_projection_lease::{
    SourceAddressSubmissionPortError, SourceAddressSubmissionPortHandle,
};
use super::{
    EguiTextCommandSurfaceRootEventBatchDispatchError as Error,
    EguiTextCommandSurfaceRootEventTransport, KucOpaqueHostEffectBatch,
    KucRootEventBatchDispatcher, RootEventPayload,
};

type DispatchResult<E> = Result<(), Error<E>>;

impl EguiTextCommandSurfaceRootEventTransport {
    pub(super) fn validate_current_actions<E>(&self) -> DispatchResult<E> {
        if self
            .payload
            .navigation_submissions
            .iter()
            .any(|submission| !submission.is_current())
        {
            return Err(Error::NavigationPort(NavigationPortError::StaleProjection));
        }
        if !self.payload.global_actions.is_empty()
            && self
                .global_guard
                .as_ref()
                .is_none_or(|guard| !guard.is_valid())
        {
            return Err(Error::StaleGlobalAction);
        }
        Ok(())
    }
}

impl RootEventPayload {
    pub(super) fn dispatch_children<D: KucRootEventBatchDispatcher>(
        mut self,
        dispatcher: &mut D,
        source_port: Option<SourceAddressSubmissionPortHandle>,
        effect: Option<KucOpaqueHostEffectBatch>,
    ) -> DispatchResult<D::Error> {
        self.dispatch_standard(dispatcher)?;
        dispatcher
            .dispatch_status_bar_events(self.status_bar.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_diagnostics_list_events(self.diagnostics_list.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_selection_dialog_events(std::mem::take(&mut self.selection_dialog))
            .map_err(Error::Dispatcher)?;
        for submission in self.source_address_submissions {
            let Some(port) = source_port.as_ref() else {
                return Err(Error::SourceAddressPort(
                    SourceAddressSubmissionPortError::Rejected,
                ));
            };
            port.forward_submission(submission)
                .map_err(Error::SourceAddressPort)?;
        }
        for submission in self.navigation_submissions {
            submission.forward().map_err(Error::NavigationPort)?;
        }
        if let Some(effect) = effect {
            dispatcher
                .consume_opaque_host_effect_batch(effect)
                .map_err(|_| Error::OpaqueHostEffect)?;
        }
        Ok(())
    }

    fn dispatch_standard<D: KucRootEventBatchDispatcher>(
        &mut self,
        dispatcher: &mut D,
    ) -> DispatchResult<D::Error> {
        dispatcher
            .dispatch_global_action_events(std::mem::take(&mut self.global_actions))
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_text_events(std::mem::take(&mut self.text))
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_toolbar_events(self.toolbar.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_floating_events(self.floating.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_search_events(self.search.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        dispatcher
            .dispatch_context_menu_events(self.context_menu.take().unwrap_or_default())
            .map_err(Error::Dispatcher)?;
        Ok(())
    }
}
