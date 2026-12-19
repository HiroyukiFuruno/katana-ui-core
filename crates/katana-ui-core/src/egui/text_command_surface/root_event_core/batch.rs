use super::*;

impl EguiTextCommandSurfaceRootEventBatch {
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

    pub(crate) fn refresh_correlation_fingerprint(&self) {
        *self.correlation_fingerprint.borrow_mut() = RootEventCorrelationFingerprint::compose(
            &self.root_identity,
            self.state_revision,
            &self.event_batch_fingerprint.borrow(),
        );
    }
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
