use super::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactLeafId,
    ConsumerArtifactSearchNavigationKey, GenericEffectClass, GenericInteractionClass,
};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfacePresentationToken,
};

/// One plan binding. Its presentation token remains opaque and is consumed by KUC.
pub struct ConsumerArtifactStageBinding {
    pub(super) leaf: ConsumerArtifactLeafId,
    pub(super) interaction: GenericInteractionClass,
    pub(super) effect: GenericEffectClass,
    pub(super) token: Option<EguiTextCommandSurfacePresentationToken>,
    pub(super) lease: Option<EguiTextCommandSurfaceHostProjectionLease>,
    pub(super) search_navigation_key: Option<ConsumerArtifactSearchNavigationKey>,
    pub(super) clipboard_operation: Option<ConsumerArtifactClipboardOperation>,
    action_target: Option<String>,
}

impl ConsumerArtifactStageBinding {
    pub(super) fn token(&self) -> Option<&EguiTextCommandSurfacePresentationToken> {
        self.token.as_ref().or_else(|| {
            self.lease
                .as_ref()
                .map(EguiTextCommandSurfaceHostProjectionLease::token)
        })
    }

    pub(super) fn take_token(&mut self) -> Option<EguiTextCommandSurfacePresentationToken> {
        self.token.take()
    }

    pub(super) fn take_root_lease(&mut self) -> Option<EguiTextCommandSurfaceHostProjectionLease> {
        self.lease.take()
    }

    /// Retains one KUC-issued lease without exposing its token or host router.
    #[must_use]
    pub fn from_host_projection_lease(
        leaf: ConsumerArtifactLeafId,
        action_target: impl Into<String>,
        interaction: GenericInteractionClass,
        effect: GenericEffectClass,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Self {
        Self {
            leaf,
            interaction,
            effect,
            token: None,
            lease: Some(lease),
            search_navigation_key: None,
            clipboard_operation: None,
            action_target: Some(action_target.into()),
        }
    }

    #[must_use]
    pub fn new(
        leaf: ConsumerArtifactLeafId,
        interaction: GenericInteractionClass,
        effect: GenericEffectClass,
        token: EguiTextCommandSurfacePresentationToken,
    ) -> Self {
        let action_target = leaf.as_str().to_owned();
        Self::new_with_action_target(leaf, action_target, interaction, effect, token)
    }

    #[must_use]
    pub fn new_with_action_target(
        leaf: ConsumerArtifactLeafId,
        action_target: impl Into<String>,
        interaction: GenericInteractionClass,
        effect: GenericEffectClass,
        token: EguiTextCommandSurfacePresentationToken,
    ) -> Self {
        Self {
            leaf,
            interaction,
            effect,
            token: Some(token),
            lease: None,
            search_navigation_key: None,
            clipboard_operation: None,
            action_target: Some(action_target.into()),
        }
    }

    #[must_use]
    pub(super) fn action_target(&self) -> &str {
        self.action_target
            .as_ref()
            .map_or(self.leaf.as_str(), String::as_str)
    }

    /// Replaces the default pointer Search trace with one focused query-key route.
    #[must_use]
    pub const fn search_navigation_key(
        mut self,
        value: ConsumerArtifactSearchNavigationKey,
    ) -> Self {
        self.search_navigation_key = Some(value);
        self
    }

    /// Creates an optional V2 clipboard stage bound to an opaque leaf and root token.
    #[must_use]
    pub fn clipboard(
        leaf: ConsumerArtifactLeafId,
        operation: ConsumerArtifactClipboardOperation,
        effect: GenericEffectClass,
        token: EguiTextCommandSurfacePresentationToken,
    ) -> Self {
        let action_target = leaf.as_str().to_owned();
        Self {
            leaf,
            interaction: GenericInteractionClass::Clipboard,
            effect,
            token: Some(token),
            lease: None,
            search_navigation_key: None,
            clipboard_operation: Some(operation),
            action_target: Some(action_target),
        }
    }

    /// Creates an optional V2 clipboard stage while retaining the host-owned lease.
    #[must_use]
    pub fn clipboard_from_host_projection_lease(
        leaf: ConsumerArtifactLeafId,
        operation: ConsumerArtifactClipboardOperation,
        effect: GenericEffectClass,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Self {
        let action_target = leaf.as_str().to_owned();
        Self {
            leaf,
            interaction: GenericInteractionClass::Clipboard,
            effect,
            token: None,
            lease: Some(lease),
            search_navigation_key: None,
            clipboard_operation: Some(operation),
            action_target: Some(action_target),
        }
    }
}

impl std::fmt::Debug for ConsumerArtifactStageBinding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConsumerArtifactStageBinding")
            .field("leaf", &self.leaf)
            .field("interaction", &self.interaction)
            .field("effect", &self.effect)
            .finish_non_exhaustive()
    }
}
