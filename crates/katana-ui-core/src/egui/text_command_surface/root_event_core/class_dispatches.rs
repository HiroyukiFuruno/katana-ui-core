use super::*;

impl EguiTextCommandSurfaceRootEventBatch {
    pub(crate) fn current_context(&self) -> KucRootEventBatchContext {
        let transport = self.transport.borrow();
        let (text_events, toolbar_events, floating_events, search_events, context_menu_events) =
            transport.as_ref().map_or_else(
                || (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                |transport| {
                    (
                        transport.payload.text.clone(),
                        transport.payload.toolbar.clone().unwrap_or_default(),
                        transport.payload.floating.clone().unwrap_or_default(),
                        transport.payload.search.clone().unwrap_or_default(),
                        transport.payload.context_menu.clone().unwrap_or_default(),
                    )
                },
            );
        drop(transport);
        KucRootEventBatchContext {
            root_identity: self.root_identity.clone(),
            state_revision: self.state_revision,
            correlation_fingerprint: self.correlation_fingerprint.borrow().clone(),
            class_dispatches: self.class_dispatches(),
            text_events,
            toolbar_events,
            floating_events,
            search_events,
            context_menu_events,
        }
    }

    pub(super) fn class_dispatches(
        &self,
    ) -> [EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CHILD_CLASS_COUNT] {
        let transport = self.transport.borrow();
        let Some(transport) = transport.as_ref() else {
            return Self::empty_class_dispatches();
        };
        [
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Text,
                event_count: transport.payload.text.len(),
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Toolbar,
                event_count: transport.payload.toolbar.as_ref().map_or(0, Vec::len),
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Floating,
                event_count: transport.payload.floating.as_ref().map_or(0, Vec::len),
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Search,
                event_count: transport.payload.search.as_ref().map_or(0, Vec::len),
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::ContextMenu,
                event_count: transport.payload.context_menu.as_ref().map_or(0, Vec::len),
            },
        ]
    }

    pub(super) fn empty_class_dispatches()
    -> [EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CHILD_CLASS_COUNT] {
        [
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Text,
                event_count: 0,
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Toolbar,
                event_count: 0,
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Floating,
                event_count: 0,
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::Search,
                event_count: 0,
            },
            EguiTextCommandSurfaceRootEventClassDispatch {
                child_class: EguiTextCommandSurfaceRootEventChildClass::ContextMenu,
                event_count: 0,
            },
        ]
    }

    /// Forwards this batch once to a generic KUC callback.
    pub fn forward_once<Forwarder>(
        &self,
        forwarder: &mut Forwarder,
    ) -> Result<
        EguiTextCommandSurfaceRootEventForwardingReceipt,
        EguiTextCommandSurfaceRootEventBatchForwardError<Forwarder::Error>,
    >
    where
        Forwarder: KucRootEventBatchForwarder,
    {
        let transport = self
            .transport
            .borrow_mut()
            .take()
            .ok_or(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)?;
        let receipt = self.receipt();
        forwarder
            .forward_root_event_batch(transport)
            .map_err(EguiTextCommandSurfaceRootEventBatchForwardError::Forwarder)?;
        Ok(receipt)
    }

    pub(crate) fn new(payload: RootEventPayload, event_batch_fingerprint: String) -> Self {
        let event_cardinality = payload.event_cardinality();
        let correlation_fingerprint =
            RootEventCorrelationFingerprint::compose("", 0, &event_batch_fingerprint);
        Self {
            transport: RefCell::new(Some(EguiTextCommandSurfaceRootEventTransport {
                payload,
                opaque_host_effect_batch: None,
            })),
            root_identity: String::new(),
            state_revision: 0,
            correlation_fingerprint: RefCell::new(correlation_fingerprint),
            event_batch_fingerprint: RefCell::new(event_batch_fingerprint),
            event_cardinality: Cell::new(event_cardinality),
            search_detached: Cell::new(false),
            command_detached: Cell::new(false),
            context_menu_detached: Cell::new(false),
        }
    }

    pub(crate) fn has_events(&self) -> bool {
        self.event_cardinality.get() != 0
    }

    #[cfg(test)]
    pub(crate) fn event_cardinality(&self) -> usize {
        self.event_cardinality.get()
    }

    pub(crate) fn set_root_metadata(&mut self, root_identity: &str, state_revision: u64) {
        self.root_identity = root_identity.to_owned();
        self.state_revision = state_revision;
        self.refresh_correlation_fingerprint();
    }

    pub(super) fn receipt(&self) -> EguiTextCommandSurfaceRootEventForwardingReceipt {
        EguiTextCommandSurfaceRootEventForwardingReceipt {
            root_identity: self.root_identity.clone(),
            state_revision: self.state_revision,
            correlation_fingerprint: self.correlation_fingerprint.borrow().clone(),
            event_batch_fingerprint: self.event_batch_fingerprint.borrow().clone(),
            consumed_once: true,
            event_cardinality: self.event_cardinality.get(),
        }
    }
}
