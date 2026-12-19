use super::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, DiagnosticsListEvent,
    FloatingCommandToolbarEvent, KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    SourceAddressSubmissionPortError, StatusBarEvent, TextSurfaceEvent,
};

#[derive(Debug, PartialEq, Eq)]
pub enum EguiTextCommandSurfaceRootEventBatchDispatchError<DispatcherError> {
    NavigationPort(super::super::super::navigation_projection::NavigationPortError),
    AlreadyConsumed,
    Dispatcher(DispatcherError),
    OpaqueHostEffect,
    SourceAddressPort(SourceAddressSubmissionPortError),
    StaleGlobalAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EguiTextCommandSurfaceRootEventChildClass {
    SelectionDialog,
    GlobalAction,
    Text,
    Toolbar,
    Floating,
    Search,
    ContextMenu,
    StatusBar,
    DiagnosticsList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootEventClassDispatch {
    pub child_class: EguiTextCommandSurfaceRootEventChildClass,
    pub event_count: usize,
}

/// Typed failure for one-shot root event forwarding.
#[derive(Debug)]
pub enum EguiTextCommandSurfaceRootEventBatchForwardError<ForwarderError> {
    AlreadyConsumed,
    Forwarder(ForwarderError),
    GlobalAuthorizationRequired,
    GlobalAuthorizationFailed,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EguiTextCommandSurfaceRootEventSearchDetachError {
    AlreadyConsumed,
    AlreadyDetached,
    Serialization,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EguiTextCommandSurfaceRootEventCommandDetachError {
    AlreadyConsumed,
    AlreadyDetached,
    Serialization,
}

/// Generic callback used to dispatch one-time root event payload per child class.
pub trait KucRootEventBatchDispatcher {
    type Error;

    fn dispatch_global_action_events(
        &mut self,
        _events: Vec<super::super::KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_selection_dialog_events(
        &mut self,
        _events: Vec<super::super::super::SelectionDialogEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_text_events(&mut self, events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error>;
    fn dispatch_toolbar_events(
        &mut self,
        events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error>;
    fn dispatch_floating_events(
        &mut self,
        events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error>;
    fn dispatch_search_events(
        &mut self,
        events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error>;
    fn dispatch_context_menu_events(
        &mut self,
        events: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error>;

    fn dispatch_status_bar_events(
        &mut self,
        _events: Vec<StatusBarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_diagnostics_list_events(
        &mut self,
        _events: Vec<DiagnosticsListEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn consume_opaque_host_effect_batch(
        &mut self,
        effect_batch: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        effect_batch.consume_once()
    }
}
