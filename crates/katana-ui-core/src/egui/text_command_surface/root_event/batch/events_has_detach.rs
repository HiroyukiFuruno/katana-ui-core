use super::{
    Cell, CommandChromeSearchEvent, EguiTextCommandSurfaceRootEventBatch,
    EguiTextCommandSurfaceRootEventBatchForwardError,
    EguiTextCommandSurfaceRootEventForwardingReceipt,
    EguiTextCommandSurfaceRootEventSearchDetachError, EguiTextCommandSurfaceRootEventTransport,
    KucRootEventBatchForwarder, RefCell, RootEventFingerprint, RootEventPayload,
    SourceAddressSubmissionPortHandle,
};

impl EguiTextCommandSurfaceRootEventBatch {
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
        {
            let transport = self.transport.borrow();
            if let Some(transport) = transport.as_ref()
                && !transport.payload.global_actions.is_empty()
            {
                match &transport.global_guard {
                None => return Err(EguiTextCommandSurfaceRootEventBatchForwardError::GlobalAuthorizationRequired),
                Some(guard) if !guard.is_valid() => return Err(EguiTextCommandSurfaceRootEventBatchForwardError::GlobalAuthorizationFailed),
                Some(_) => {}
            }
            }
        }
        let transport = self
            .transport
            .borrow_mut()
            .take()
            .ok_or(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)?;
        let _ = &transport.payload;
        let receipt = self.receipt();
        forwarder
            .forward_root_event_batch(transport)
            .map_err(EguiTextCommandSurfaceRootEventBatchForwardError::Forwarder)?;
        Ok(receipt)
    }

    #[cfg(test)]
    pub(in super::super) fn new(
        payload: RootEventPayload,
        event_batch_fingerprint: String,
    ) -> Self {
        Self::with_source_address_port(payload, event_batch_fingerprint, None)
    }

    pub(in super::super) fn with_source_address_port(
        payload: RootEventPayload,
        event_batch_fingerprint: String,
        source_address_submission_port: Option<SourceAddressSubmissionPortHandle>,
    ) -> Self {
        let event_cardinality = payload.event_cardinality();
        let correlation_fingerprint =
            RootEventFingerprint::correlation_fingerprint("", 0, &event_batch_fingerprint);
        Self {
            frame_serial: 0,
            transport: std::cell::RefCell::new(Some(EguiTextCommandSurfaceRootEventTransport {
                payload,
                global_guard: None,
                opaque_host_effect_batch: None,
                source_address_submission_port,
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

    pub(crate) fn has_global_events(&self) -> bool {
        self.transport
            .borrow()
            .as_ref()
            .is_some_and(|transport| !transport.payload.global_actions.is_empty())
    }

    pub(crate) fn has_events(&self) -> bool {
        self.event_cardinality.get() != 0
    }

    #[cfg(test)]
    pub(crate) fn event_cardinality(&self) -> usize {
        self.event_cardinality.get()
    }

    pub(crate) fn detach_search_events(
        &self,
    ) -> Result<Vec<CommandChromeSearchEvent>, EguiTextCommandSurfaceRootEventSearchDetachError>
    {
        let mut transport = self.transport.borrow_mut();
        let transport = transport
            .as_mut()
            .ok_or(EguiTextCommandSurfaceRootEventSearchDetachError::AlreadyConsumed)?;
        if self.search_detached.replace(true) {
            return Err(EguiTextCommandSurfaceRootEventSearchDetachError::AlreadyDetached);
        }
        let search_events = transport.payload.search.take().unwrap_or_default();
        self.event_cardinality
            .set(transport.payload.event_cardinality());
        *self.event_batch_fingerprint.borrow_mut() =
            RootEventFingerprint::fingerprint_payload(&transport.payload)
                .map_err(|_| EguiTextCommandSurfaceRootEventSearchDetachError::Serialization)?;
        *self.correlation_fingerprint.borrow_mut() = RootEventFingerprint::correlation_fingerprint(
            &self.root_identity,
            self.state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
        Ok(search_events)
    }

    pub(crate) fn detach_search_events_exclusively(
        &self,
    ) -> Result<Vec<CommandChromeSearchEvent>, EguiTextCommandSurfaceRootEventSearchDetachError>
    {
        let search_events = self.detach_search_events()?;
        if search_events.is_empty() {
            return Ok(search_events);
        }
        let mut transport = self.transport.borrow_mut();
        let transport = transport
            .as_mut()
            .ok_or(EguiTextCommandSurfaceRootEventSearchDetachError::AlreadyConsumed)?;
        /* WHY: A sanitized search control and the text child can observe the same
         * RawInput frame; the search capability owns that physical input exclusively. */
        transport.payload.text.clear();
        self.event_cardinality
            .set(transport.payload.event_cardinality());
        *self.event_batch_fingerprint.borrow_mut() =
            RootEventFingerprint::fingerprint_payload(&transport.payload)
                .map_err(|_| EguiTextCommandSurfaceRootEventSearchDetachError::Serialization)?;
        *self.correlation_fingerprint.borrow_mut() = RootEventFingerprint::correlation_fingerprint(
            &self.root_identity,
            self.state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
        Ok(search_events)
    }

    pub(crate) fn set_root_frame_serial(&mut self, frame_serial: u64) {
        self.frame_serial = frame_serial;
    }

    pub(super) fn receipt(&self) -> EguiTextCommandSurfaceRootEventForwardingReceipt {
        EguiTextCommandSurfaceRootEventForwardingReceipt {
            frame_serial: self.frame_serial,
            root_identity: self.root_identity.clone(),
            state_revision: self.state_revision,
            correlation_fingerprint: self.correlation_fingerprint.borrow().clone(),
            event_batch_fingerprint: self.event_batch_fingerprint.borrow().clone(),
            consumed_once: true,
            event_cardinality: self.event_cardinality.get(),
        }
    }
}
