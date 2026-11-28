#[cfg(test)]
use super::super::super::source_address_projection_lease::SourceAddressSubmissionPortHandle;
use super::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventDispatchReceipt, EguiTextCommandSurfaceRootEventTransport,
    KucOpaqueHostEffectBatch, KucRootEventBatchDispatcher,
};

impl EguiTextCommandSurfaceRootEventTransport {
    #[cfg(test)]
    #[must_use]
    pub(crate) fn with_source_address_submission_port(
        mut self,
        port: Option<SourceAddressSubmissionPortHandle>,
    ) -> Self {
        self.source_address_submission_port = port;
        self
    }

    /// Attaches a host-owned opaque effect batch to this one-shot transport.
    #[must_use]
    pub fn with_opaque_host_effect_batch(mut self, effect_batch: KucOpaqueHostEffectBatch) -> Self {
        self.opaque_host_effect_batch = Some(effect_batch);
        self
    }

    pub fn dispatch_once<Dispatcher>(
        self,
        dispatcher: &mut Dispatcher,
    ) -> Result<
        EguiTextCommandSurfaceRootEventDispatchReceipt,
        EguiTextCommandSurfaceRootEventBatchDispatchError<Dispatcher::Error>,
    >
    where
        Dispatcher: KucRootEventBatchDispatcher,
    {
        self.validate_current_actions()?;
        let receipt = self.payload.dispatch_receipt();
        self.payload.dispatch_children(
            dispatcher,
            self.source_address_submission_port,
            self.opaque_host_effect_batch,
        )?;

        Ok(receipt)
    }
}

impl std::fmt::Debug for EguiTextCommandSurfaceRootEventTransport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("EguiTextCommandSurfaceRootEventTransport(..)")
    }
}
