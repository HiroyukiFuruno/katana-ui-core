use super::{
    EguiTextCommandSurfaceRootEventChildClass as Class,
    EguiTextCommandSurfaceRootEventClassDispatch as Dispatch,
    EguiTextCommandSurfaceRootEventDispatchReceipt, RootEventPayload,
};

fn count(child_class: Class, event_count: usize) -> Dispatch {
    Dispatch {
        child_class,
        event_count,
    }
}

impl RootEventPayload {
    pub(super) fn dispatch_receipt(&self) -> EguiTextCommandSurfaceRootEventDispatchReceipt {
        EguiTextCommandSurfaceRootEventDispatchReceipt {
            class_count: super::ROOT_EVENT_CLASS_COUNT
                - usize::from(self.global_actions.is_empty()),
            class_dispatches: [
                count(Class::Text, self.text.len()),
                count(Class::Toolbar, self.toolbar.as_ref().map_or(0, Vec::len)),
                count(Class::Floating, self.floating.as_ref().map_or(0, Vec::len)),
                count(Class::Search, self.search.as_ref().map_or(0, Vec::len)),
                count(
                    Class::ContextMenu,
                    self.context_menu.as_ref().map_or(0, Vec::len),
                ),
                count(
                    Class::StatusBar,
                    self.status_bar.as_ref().map_or(0, Vec::len),
                ),
                count(
                    Class::DiagnosticsList,
                    self.diagnostics_list.as_ref().map_or(0, Vec::len),
                ),
                count(Class::SelectionDialog, self.selection_dialog.len()),
                count(Class::GlobalAction, self.global_actions.len()),
            ],
        }
    }
}
