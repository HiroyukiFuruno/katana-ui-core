use super::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventDispatchReceipt, EguiTextCommandSurfaceRootEventTransport,
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder, RootEventForwarderBridge, RootEventForwarderBridgeError,
    SanitizedCommandActivationTransport, SanitizedContextMenuActivationTransport,
    SanitizedDocumentRootEventDispatchError, SanitizedDocumentRootEventForwarder,
    SanitizedDocumentRootEventTransport, SanitizedSearchEventTransport,
    SanitizedTabProjectionClosedEvent, command_event_fingerprint, context_menu_event_fingerprint,
    search_event_fingerprint, tab_event_fingerprint,
};

impl SanitizedDocumentRootEventTransport {
    /// Relays the opaque root event to the actual host dispatcher exactly once.
    pub fn dispatch_root_once<Dispatcher>(
        &mut self,
        dispatcher: &mut Dispatcher,
    ) -> Result<
        EguiTextCommandSurfaceRootEventDispatchReceipt,
        SanitizedDocumentRootEventDispatchError<Dispatcher::Error>,
    >
    where
        Dispatcher: KucRootEventBatchDispatcher,
    {
        let transport = self
            .root_transport
            .take()
            .ok_or(SanitizedDocumentRootEventDispatchError::AlreadyConsumed)?;
        match transport.dispatch_once(dispatcher) {
            Ok(receipt) => Ok(receipt),
            Err(EguiTextCommandSurfaceRootEventBatchDispatchError::Dispatcher(error)) => {
                Err(SanitizedDocumentRootEventDispatchError::Child(error))
            }
            Err(
                EguiTextCommandSurfaceRootEventBatchDispatchError::AlreadyConsumed
                | EguiTextCommandSurfaceRootEventBatchDispatchError::OpaqueHostEffect
                | EguiTextCommandSurfaceRootEventBatchDispatchError::StaleGlobalAction
                | EguiTextCommandSurfaceRootEventBatchDispatchError::NavigationPort(_)
                | EguiTextCommandSurfaceRootEventBatchDispatchError::SourceAddressPort(_),
            ) => Err(SanitizedDocumentRootEventDispatchError::OpaqueHostEffect),
        }
    }
}

impl std::fmt::Debug for SanitizedDocumentRootEventTransport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SanitizedDocumentRootEventTransport")
            .field("payload", &"<opaque>")
            .finish()
    }
}

impl<Forwarder> KucRootEventBatchForwarder for RootEventForwarderBridge<'_, Forwarder>
where
    Forwarder: SanitizedDocumentRootEventForwarder,
{
    type Error = RootEventForwarderBridgeError<Forwarder::Error>;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        let tab_closed_events = self
            .tab_closed_events
            .borrow_mut()
            .take()
            .ok_or(RootEventForwarderBridgeError::InconsistentTabEventBatch)?;
        let search_events = self
            .search_events
            .borrow_mut()
            .take()
            .ok_or(RootEventForwarderBridgeError::InconsistentSearchEventBatch)?;
        let command_events = self
            .command_events
            .borrow_mut()
            .take()
            .ok_or(RootEventForwarderBridgeError::InconsistentCommandEventBatch)?;
        let context_menu_events = self
            .context_menu_events
            .borrow_mut()
            .take()
            .ok_or(RootEventForwarderBridgeError::InconsistentContextMenuEventBatch)?;
        self.record_event_fingerprints(
            &tab_closed_events,
            &search_events,
            &command_events,
            &context_menu_events,
        );
        let effect_batch = KucOpaqueHostEffectBatch::from_handler(move || {
            for mut event in command_events {
                event.invoke_once().map_err(|_| KucOpaqueHostEffectError)?;
            }
            for mut event in context_menu_events {
                event.invoke_once().map_err(|_| KucOpaqueHostEffectError)?;
            }
            for mut event in search_events {
                event.invoke_once().map_err(|_| KucOpaqueHostEffectError)?;
            }
            Ok(())
        });
        let transport = transport.with_opaque_host_effect_batch(effect_batch);
        let transport = SanitizedDocumentRootEventTransport {
            root_transport: Some(transport),
        };
        let _ = &transport.root_transport;
        self.forwarder
            .forward_sanitized_document_root_event(transport)
            .map_err(RootEventForwarderBridgeError::Forwarder)
    }
}

impl<F> RootEventForwarderBridge<'_, F> {
    pub(super) fn record_event_fingerprints(
        &mut self,
        tab_closed_events: &[SanitizedTabProjectionClosedEvent],
        search_events: &[SanitizedSearchEventTransport],
        command_events: &[SanitizedCommandActivationTransport],
        context_menu_events: &[SanitizedContextMenuActivationTransport],
    ) {
        for event in tab_closed_events {
            event.read_for_transport();
        }
        for event in search_events {
            event.read_for_transport();
        }
        self.tab_event_count = tab_closed_events.len();
        self.tab_event_fingerprint = tab_event_fingerprint(tab_closed_events);
        self.search_event_count = search_events.len();
        self.search_event_fingerprint = search_event_fingerprint(search_events);
        self.command_event_count = command_events.len();
        self.command_event_fingerprint = command_event_fingerprint(command_events);
        self.context_menu_event_count = context_menu_events.len();
        self.context_menu_event_fingerprint = context_menu_event_fingerprint(context_menu_events);
    }
}
