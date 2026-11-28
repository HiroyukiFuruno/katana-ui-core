use super::ROOT_EVENT_CLASS_COUNT;
use super::{
    EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootEventChildClass,
    EguiTextCommandSurfaceRootEventClassDispatch, KucOpaqueHostEffectAttachError,
    KucOpaqueHostEffectBatch, KucRootEventBatchContext,
};

impl EguiTextCommandSurfaceRootEventBatch {
    pub(crate) fn current_context(&self) -> KucRootEventBatchContext {
        let mut context = self.empty_context();
        if let Some(transport) = self.transport.borrow().as_ref() {
            context.copy_payload(&transport.payload);
        }
        context
    }

    fn empty_context(&self) -> KucRootEventBatchContext {
        KucRootEventBatchContext {
            root_identity: self.root_identity.clone(),
            state_revision: self.state_revision,
            correlation_fingerprint: self.correlation_fingerprint.borrow().clone(),
            class_dispatches: self.class_dispatches(),
            class_count: ROOT_EVENT_CLASS_COUNT - 1,
            text_events: Vec::new(),
            toolbar_events: Vec::new(),
            floating_events: Vec::new(),
            search_events: Vec::new(),
            context_menu_events: Vec::new(),
            status_bar_events: Vec::new(),
            diagnostics_list_events: Vec::new(),
            selection_dialog_events: Vec::new(),
            source_address_submission_count: 0,
        }
    }

    pub(crate) fn attach_opaque_host_effect_batch(
        &self,
        effect_batch: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectAttachError> {
        let mut transport = self.transport.borrow_mut();
        let transport = transport
            .as_mut()
            .ok_or(KucOpaqueHostEffectAttachError::AlreadyConsumed)?;
        if transport.opaque_host_effect_batch.is_some() {
            return Err(KucOpaqueHostEffectAttachError::AlreadyAttached);
        }
        transport.opaque_host_effect_batch = Some(effect_batch);
        Ok(())
    }

    fn class_dispatches(
        &self,
    ) -> [EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CLASS_COUNT] {
        use EguiTextCommandSurfaceRootEventChildClass::{
            ContextMenu, DiagnosticsList, Floating, GlobalAction, Search, SelectionDialog,
            StatusBar, Text, Toolbar,
        };
        let classes = [
            Text,
            Toolbar,
            Floating,
            Search,
            ContextMenu,
            StatusBar,
            DiagnosticsList,
            SelectionDialog,
            GlobalAction,
        ];
        let transport = self.transport.borrow();
        let counts = transport
            .as_ref()
            .map_or([0; ROOT_EVENT_CLASS_COUNT], |transport| {
                let payload = &transport.payload;
                [
                    payload.text.len(),
                    payload.toolbar.as_ref().map_or(0, Vec::len),
                    payload.floating.as_ref().map_or(0, Vec::len),
                    payload.search.as_ref().map_or(0, Vec::len),
                    payload.context_menu.as_ref().map_or(0, Vec::len),
                    payload.status_bar.as_ref().map_or(0, Vec::len),
                    payload.diagnostics_list.as_ref().map_or(0, Vec::len),
                    payload.selection_dialog.len(),
                    payload.global_actions.len(),
                ]
            });
        std::array::from_fn(|index| EguiTextCommandSurfaceRootEventClassDispatch {
            child_class: classes[index],
            event_count: counts[index],
        })
    }
}

impl KucRootEventBatchContext {
    fn copy_payload(&mut self, payload: &super::RootEventPayload) {
        self.text_events.clone_from(&payload.text);
        self.toolbar_events = payload.toolbar.clone().unwrap_or_default();
        self.floating_events = payload.floating.clone().unwrap_or_default();
        self.search_events = payload.search.clone().unwrap_or_default();
        self.context_menu_events = payload.context_menu.clone().unwrap_or_default();
        self.status_bar_events = payload.status_bar.clone().unwrap_or_default();
        self.diagnostics_list_events = payload.diagnostics_list.clone().unwrap_or_default();
        self.selection_dialog_events
            .clone_from(&payload.selection_dialog);
        self.source_address_submission_count = payload.source_address_submissions.len();
        if !payload.global_actions.is_empty() {
            self.class_count = ROOT_EVENT_CLASS_COUNT;
        }
    }
}
