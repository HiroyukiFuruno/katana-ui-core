use super::{
    Cell, CommandChromeToolbarEvent, EguiTextCommandSurfaceRootEventBatch,
    EguiTextCommandSurfaceRootEventCommandDetachError, FloatingCommandToolbarEvent,
    RootEventFingerprint,
};

impl EguiTextCommandSurfaceRootEventBatch {
    pub(crate) fn authorize_global(
        &self,
        generation: std::rc::Weak<Cell<u64>>,
        epoch: u64,
        committed: std::rc::Rc<dyn Fn() -> bool>,
    ) -> bool {
        let mut transport = self.transport.borrow_mut();
        let Some(transport) = transport.as_mut() else {
            return false;
        };
        transport.global_guard = Some(super::super::GlobalActionGuard {
            generation,
            epoch,
            committed,
        });
        true
    }

    pub(crate) fn detach_command_events(
        &self,
    ) -> Result<
        (
            Vec<CommandChromeToolbarEvent>,
            Vec<FloatingCommandToolbarEvent>,
        ),
        EguiTextCommandSurfaceRootEventCommandDetachError,
    > {
        let mut transport = self.transport.borrow_mut();
        let transport = transport
            .as_mut()
            .ok_or(EguiTextCommandSurfaceRootEventCommandDetachError::AlreadyConsumed)?;
        if self.command_detached.replace(true) {
            return Err(EguiTextCommandSurfaceRootEventCommandDetachError::AlreadyDetached);
        }
        let toolbar = transport.payload.toolbar.take().unwrap_or_default();
        let floating = transport.payload.floating.take().unwrap_or_default();
        if toolbar.iter().any(command_activation_event)
            || floating.iter().any(|event| {
                matches!(
                    event,
                    FloatingCommandToolbarEvent::Toolbar { event }
                        if command_activation_event(event)
                )
            })
        {
            /* WHY: A focused command control and the text child can observe the same
             * RawInput frame; activation owns that input at the sanitized root boundary. */
            transport.payload.text.clear();
        }
        self.event_cardinality
            .set(transport.payload.event_cardinality());
        *self.event_batch_fingerprint.borrow_mut() =
            RootEventFingerprint::fingerprint_payload(&transport.payload)
                .map_err(|_| EguiTextCommandSurfaceRootEventCommandDetachError::Serialization)?;
        *self.correlation_fingerprint.borrow_mut() = RootEventFingerprint::correlation_fingerprint(
            &self.root_identity,
            self.state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
        Ok((toolbar, floating))
    }

    pub(crate) fn detach_context_menu_events(
        &self,
    ) -> Result<
        Vec<crate::molecule::selection::ContextMenuEvent>,
        EguiTextCommandSurfaceRootEventCommandDetachError,
    > {
        let mut transport = self.transport.borrow_mut();
        let transport = transport
            .as_mut()
            .ok_or(EguiTextCommandSurfaceRootEventCommandDetachError::AlreadyConsumed)?;
        if self.context_menu_detached.replace(true) {
            return Err(EguiTextCommandSurfaceRootEventCommandDetachError::AlreadyDetached);
        }
        let events = transport.payload.context_menu.take().unwrap_or_default();
        self.event_cardinality
            .set(transport.payload.event_cardinality());
        *self.event_batch_fingerprint.borrow_mut() =
            RootEventFingerprint::fingerprint_payload(&transport.payload)
                .map_err(|_| EguiTextCommandSurfaceRootEventCommandDetachError::Serialization)?;
        *self.correlation_fingerprint.borrow_mut() = RootEventFingerprint::correlation_fingerprint(
            &self.root_identity,
            self.state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
        Ok(events)
    }

    pub(crate) fn set_root_metadata(&mut self, root_identity: &str, state_revision: u64) {
        self.root_identity = root_identity.to_owned();
        self.state_revision = state_revision;
        *self.correlation_fingerprint.borrow_mut() = RootEventFingerprint::correlation_fingerprint(
            root_identity,
            state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
    }
}

pub(super) fn command_activation_event(event: &CommandChromeToolbarEvent) -> bool {
    matches!(
        event,
        CommandChromeToolbarEvent::CommandActivated { .. }
            | CommandChromeToolbarEvent::AcceleratorTriggered { .. }
            | CommandChromeToolbarEvent::DropdownItemActivated { .. }
    )
}

impl std::fmt::Debug for EguiTextCommandSurfaceRootEventBatch {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EguiTextCommandSurfaceRootEventBatch")
            .field("root_identity", &self.root_identity)
            .field("state_revision", &self.state_revision)
            .field(
                "correlation_fingerprint",
                &self.correlation_fingerprint.borrow(),
            )
            .field(
                "event_batch_fingerprint",
                &self.event_batch_fingerprint.borrow(),
            )
            .field("consumed_once", &self.transport.borrow().is_none())
            .field("event_cardinality", &self.event_cardinality.get())
            .finish()
    }
}
