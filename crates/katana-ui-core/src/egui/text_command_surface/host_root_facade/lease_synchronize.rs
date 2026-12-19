use super::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceRootEventBatchForwardError,
    EguiTextCommandSurfaceRootEventForwardingReceipt, EguiTextCommandSurfaceRootFactoryError,
    KucRootEventBatchForwarder,
};

impl EguiTextCommandSurfaceHostRoot {
    /// 新しいトークンを適用し、非公開のhost効果ルーターを置き換える。
    pub fn synchronize_with_lease(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<bool, EguiTextCommandSurfaceRootFactoryError> {
        let (token, attachments) = lease.into_parts_with_attachments();
        self.process.synchronize_with_router(
            token.revision,
            super::super::host_root_token_codec::decode_token(&token)?,
            attachments,
        )
    }

    /// 先に発行したleaseを進め、これまでにdispatchしたイベントによる状態を保持する。
    #[cfg(any(test, feature = "storybook-artifacts"))]
    pub(crate) fn synchronize_with_lease_preserving_state(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<bool, EguiTextCommandSurfaceRootFactoryError> {
        let (token, attachments) = lease.into_parts_with_attachments();
        self.process.synchronize_router_preserving_state(
            token.revision,
            super::super::host_root_token_codec::decode_token(&token)?,
            attachments,
        )
    }

    /// このrootと確定済み最新frameを照合し、全イベントを一度だけ配送する。
    pub fn forward_global_events_once<F>(
        &self,
        frame: &EguiTextCommandSurfaceHostRootFrame,
        forwarder: &mut F,
    ) -> Result<
        EguiTextCommandSurfaceRootEventForwardingReceipt,
        EguiTextCommandSurfaceRootEventBatchForwardError<F::Error>,
    >
    where
        F: KucRootEventBatchForwarder,
    {
        let valid = frame.global_generation.upgrade().is_some_and(|generation| {
            std::rc::Rc::ptr_eq(&generation, &self.process.root.global_generation)
                && generation.get() == frame.global_epoch
        }) && frame.global_commit.is_committed();
        if !valid {
            return Err(
                EguiTextCommandSurfaceRootEventBatchForwardError::GlobalAuthorizationFailed,
            );
        }
        let commit = frame.global_commit.clone();
        if !frame.output.events().authorize_global(
            frame.global_generation.clone(),
            frame.global_epoch,
            std::rc::Rc::new(move || commit.is_committed()),
        ) {
            return Err(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed);
        }
        frame.output.events().forward_once(forwarder)
    }
}
