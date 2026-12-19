const TOOLBAR_DISPATCH_FAILURE: usize = 3;

pub(super) struct DispatcherError;

pub(super) struct StageFailingDispatcher {
    pub(super) fail_at: EguiTextCommandSurfaceRootEventChildClass,
    pub(super) calls: Vec<EguiTextCommandSurfaceRootEventChildClass>,
}

impl KucRootEventBatchDispatcher for StageFailingDispatcher {
    type Error = EguiTextCommandSurfaceRootEventChildClass;

    fn dispatch_global_action_events(
        &mut self,
        _events: Vec<crate::egui::text_command_surface::KucGlobalActionEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::GlobalAction)
    }

    fn dispatch_selection_dialog_events(
        &mut self,
        _events: Vec<crate::egui::text_command_surface::SelectionDialogEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::SelectionDialog)
    }

    fn dispatch_text_events(&mut self, _events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::Text)
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::Toolbar)
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::Floating)
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::Search)
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::ContextMenu)
    }

    fn dispatch_status_bar_events(
        &mut self,
        _events: Vec<StatusBarEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::StatusBar)
    }

    fn dispatch_diagnostics_list_events(
        &mut self,
        _events: Vec<DiagnosticsListEvent>,
    ) -> Result<(), Self::Error> {
        self.dispatch(EguiTextCommandSurfaceRootEventChildClass::DiagnosticsList)
    }
}

const ROOT_CHILD_CLASS_COUNT: usize = 8;

#[path = "transport_dispatch/dispatches_transport_dispatcher.rs"]
mod dispatches_transport_dispatcher;
