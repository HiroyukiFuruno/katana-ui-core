//! Opaque event-batch projection for the retained root.
mod api;

mod batch;

mod context;

mod effect;

pub use effect::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEffectRouter,
    KucRootEventBatchForwarder,
};

mod dispatch_children;

mod dispatch_receipt;

mod dispatcher;

mod global_guard;

use global_guard::GlobalActionGuard;

mod receipt;

mod transport;

const ROOT_EVENT_CLASS_COUNT: usize = 9;

const ROOT_EVENT_SEARCH_INDEX: usize = 3;

const ROOT_EVENT_CONTEXT_MENU_INDEX: usize = 4;

const ROOT_EVENT_STATUS_BAR_INDEX: usize = 5;

const ROOT_EVENT_DIAGNOSTICS_INDEX: usize = 6;

const ROOT_EVENT_SELECTION_DIALOG_INDEX: usize = 7;

use super::super::source_address_projection_lease::{
    SourceAddressSubmissionPortError, SourceAddressSubmissionPortHandle,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use crate::molecule::structured::source_address_strip::SourceAddressSubmission;

use crate::molecule::{DiagnosticsListEvent, StatusBarEvent};

use crate::text_surface::TextSurfaceEvent;

use std::cell::{Cell, RefCell};

/// Generic current-root event information supplied to a host effect router.
/// Event payloads and child models remain private to KUC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KucRootEventBatchContext {
    selection_dialog_events: Vec<super::super::SelectionDialogEvent>,
    root_identity: String,
    state_revision: u64,
    correlation_fingerprint: String,
    class_dispatches: [EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CLASS_COUNT],
    class_count: usize,
    text_events: Vec<TextSurfaceEvent>,
    toolbar_events: Vec<CommandChromeToolbarEvent>,
    floating_events: Vec<FloatingCommandToolbarEvent>,
    search_events: Vec<CommandChromeSearchEvent>,
    context_menu_events: Vec<crate::molecule::selection::ContextMenuEvent>,
    source_address_submission_count: usize,
    status_bar_events: Vec<StatusBarEvent>,
    diagnostics_list_events: Vec<DiagnosticsListEvent>,
}

struct RootEventPayload {
    selection_dialog: Vec<super::super::SelectionDialogEvent>,
    global_actions: Vec<super::KucGlobalActionEvent>,
    text: Vec<TextSurfaceEvent>,
    toolbar: Option<Vec<CommandChromeToolbarEvent>>,
    floating: Option<Vec<FloatingCommandToolbarEvent>>,
    search: Option<Vec<CommandChromeSearchEvent>>,
    context_menu: Option<Vec<crate::molecule::selection::ContextMenuEvent>>,
    status_bar: Option<Vec<StatusBarEvent>>,
    diagnostics_list: Option<Vec<DiagnosticsListEvent>>,
    source_address_submissions: Vec<SourceAddressSubmission>,
    navigation_submissions: Vec<super::super::navigation_projection::NavigationSubmission>,
}

/// Opaque one-shot transport token. It has no consumer-visible semantic accessors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucOpaqueHostEffectAttachError {
    AlreadyConsumed,
    AlreadyAttached,
}

pub struct EguiTextCommandSurfaceRootEventTransport {
    global_guard: Option<GlobalActionGuard>,
    payload: RootEventPayload,
    opaque_host_effect_batch: Option<KucOpaqueHostEffectBatch>,
    source_address_submission_port: Option<SourceAddressSubmissionPortHandle>,
}

/// Deterministic receipt returned after a root event transport was forwarded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootEventForwardingReceipt {
    frame_serial: u64,
    root_identity: String,
    state_revision: u64,
    correlation_fingerprint: String,
    event_batch_fingerprint: String,
    consumed_once: bool,
    event_cardinality: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EguiTextCommandSurfaceRootEventDispatchReceipt {
    class_dispatches: [EguiTextCommandSurfaceRootEventClassDispatch; ROOT_EVENT_CLASS_COUNT],
    class_count: usize,
}

#[path = "root_event/dispatch.rs"]
mod dispatch;
pub use dispatch::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootEventChildClass,
    EguiTextCommandSurfaceRootEventClassDispatch,
};
pub(crate) use dispatch::{
    EguiTextCommandSurfaceRootEventCommandDetachError,
    EguiTextCommandSurfaceRootEventSearchDetachError,
};

/// Sealed root event batch. Its payload can leave KUC only through `forward_once`.
pub struct EguiTextCommandSurfaceRootEventBatch {
    frame_serial: u64,
    transport: std::cell::RefCell<Option<EguiTextCommandSurfaceRootEventTransport>>,
    root_identity: String,
    state_revision: u64,
    correlation_fingerprint: RefCell<String>,
    event_batch_fingerprint: RefCell<String>,
    event_cardinality: Cell<usize>,
    search_detached: Cell<bool>,
    command_detached: Cell<bool>,
    context_menu_detached: Cell<bool>,
}

pub use dispatch::KucRootEventBatchDispatcher;

#[cfg(test)]
#[path = "root_event_inline_tests.rs"]
mod tests;

#[path = "root_event/build_event_batch.rs"]
mod build_event_batch;
pub(super) use build_event_batch::build_event_batch;
