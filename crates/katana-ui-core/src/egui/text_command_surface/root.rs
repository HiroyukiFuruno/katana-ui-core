//! Closed retained root contract for KUC text-command composition.

#[path = "root/global_action_render.rs"]
mod global_action_render;

#[path = "root/global_actions.rs"]
mod global_actions;

#[path = "root/global_discard_replay.rs"]
mod global_discard_replay;

mod interaction_locator;

#[path = "root/modal_input.rs"]
mod modal_input;

#[path = "root/navigation_discard_replay.rs"]
mod navigation_discard_replay;

#[path = "root/ordered_history_input.rs"]
mod ordered_history_input;

#[cfg(test)]
#[path = "root/ordered_history_input_tests.rs"]
mod ordered_history_input_tests;

#[path = "root/projections.rs"]
mod projections;

mod root_event;

mod root_frame;

#[path = "root/root_types.rs"]
mod root_types;

#[path = "root/show.rs"]
mod show;

#[path = "root/show_children.rs"]
mod show_children;

#[path = "root/show_finish.rs"]
mod show_finish;

#[path = "root/show_input.rs"]
mod show_input;

#[path = "root/show_projections.rs"]
mod show_projections;

use super::source_address_projection_lease::SourceAddressProjectionLease;

use super::status_diagnostics_projection_lease::StatusDiagnosticsProjectionLease;

use super::tab_strip_projection_lease::TabStripProjectionLease;

use super::tab_strip_retained::TabStripRetainedState;

use super::types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    TextCommandSurfaceStyle,
};

use crate::text_raster::{PlatformTextRasterConfig, PlatformTextRasterResources};

pub use global_actions::{
    KucGlobalAction, KucGlobalActionEvent, KucGlobalActionFocusPolicy, KucGlobalActionTarget,
    KucGlobalActionsProjection, KucGlobalShortcut,
};

pub use interaction_locator::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuation,
    KucOpaqueClickContinuationError, KucOpaqueInteractionRequest, KucOpaqueSearchTraceContinuation,
    KucOpaqueTextSelectionContinuation, KucSearchTraceContinuationError,
    KucTextSelectionContinuationError,
};

pub use root_event::{
    EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootEventChildClass,
    EguiTextCommandSurfaceRootEventClassDispatch, EguiTextCommandSurfaceRootEventDispatchReceipt,
    EguiTextCommandSurfaceRootEventForwardingReceipt, EguiTextCommandSurfaceRootEventTransport,
    KucOpaqueHostEffectAttachError, KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    KucRootEffectRouter, KucRootEventBatchContext, KucRootEventBatchDispatcher,
    KucRootEventBatchForwarder,
};

pub use root_frame::{
    EguiTextCommandSurfaceRootAccessKitReference, EguiTextCommandSurfaceRootDimensions,
    EguiTextCommandSurfaceRootFrame,
};

pub use root_types::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootError, EguiTextCommandSurfaceRootOutput,
};

impl EguiTextCommandSurfaceRootOutput {
    #[must_use]
    pub const fn frame(&self) -> &EguiTextCommandSurfaceRootFrame {
        &self.frame
    }

    #[must_use]
    pub const fn events(&self) -> &EguiTextCommandSurfaceRootEventBatch {
        &self.events
    }

    /// Returns the final root-owned RGBA pixels for visual artifact encoding.
    ///
    /// The returned buffer is the already-composited root frame. Child paint
    /// plans, texture handles, and child geometry remain private to KUC.
    #[must_use]
    pub fn rgba_pixels(&self) -> &[u8] {
        &self.evidence_composite.rgba_pixels
    }

    #[must_use]
    pub const fn interaction_locator(&self) -> &interaction_locator::KucInteractionLocator {
        &self.locator
    }

    #[must_use]
    pub fn artifact_order(&self) -> &[super::types::EguiTextCommandSurfaceChild] {
        &self.artifact_order
    }

    #[must_use]
    #[cfg(any(test, feature = "storybook-artifacts"))]
    pub(crate) const fn context_menu_is_visible(&self) -> bool {
        self.context_menu_visible
    }
}

#[cfg(test)]
#[path = "root_inline_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "root_tests.rs"]
mod retained_root_tests;

#[path = "root/selection_synchronize_surface.rs"]
mod selection_synchronize_surface;
