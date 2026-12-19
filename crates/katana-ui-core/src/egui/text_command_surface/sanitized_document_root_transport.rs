#[path = "sanitized_document_root_transport/fingerprint.rs"]
mod fingerprint;

#[path = "sanitized_document_root_transport/types.rs"]
mod types;

use super::super::root::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError,
    EguiTextCommandSurfaceRootEventDispatchReceipt, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootOutput, KucOpaqueHostEffectBatch, KucOpaqueHostEffectError,
    KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};

use super::sanitized_command_event::SanitizedCommandActivationTransport;

use super::sanitized_context_event::SanitizedContextMenuActivationTransport;

use super::sanitized_search_event::SanitizedSearchEventTransport;

use super::sanitized_tab_projection::adapter::SanitizedTabProjectionClosedEvent;

use std::cell::RefCell;

pub use types::{
    SanitizedDocumentRootEventDispatchError, SanitizedDocumentRootEventForwardError,
    SanitizedDocumentRootEventForwarder, SanitizedDocumentRootEventForwardingReceipt,
    SanitizedDocumentRootEventTransport,
};

pub(super) use fingerprint::tab_event_fingerprint;

use fingerprint::{
    command_event_fingerprint, compose_correlation_fingerprint, compose_event_batch_fingerprint,
    context_menu_event_fingerprint, search_event_fingerprint,
};

struct RootEventForwarderBridge<'a, Forwarder> {
    forwarder: &'a mut Forwarder,
    tab_closed_events: &'a RefCell<Option<Vec<SanitizedTabProjectionClosedEvent>>>,
    search_events: &'a RefCell<Option<Vec<SanitizedSearchEventTransport>>>,
    command_events: &'a RefCell<Option<Vec<SanitizedCommandActivationTransport>>>,
    context_menu_events: &'a RefCell<Option<Vec<SanitizedContextMenuActivationTransport>>>,
    tab_event_count: usize,
    tab_event_fingerprint: String,
    search_event_count: usize,
    search_event_fingerprint: String,
    command_event_count: usize,
    command_event_fingerprint: String,
    context_menu_event_count: usize,
    context_menu_event_fingerprint: String,
}

enum RootEventForwarderBridgeError<ForwarderError> {
    InconsistentTabEventBatch,
    InconsistentSearchEventBatch,
    InconsistentCommandEventBatch,
    InconsistentContextMenuEventBatch,
    Forwarder(ForwarderError),
}

pub(super) fn forward_root_events_once<Forwarder>(
    output: &EguiTextCommandSurfaceRootOutput,
    tab_closed_events: &RefCell<Option<Vec<SanitizedTabProjectionClosedEvent>>>,
    search_events: &RefCell<Option<Vec<SanitizedSearchEventTransport>>>,
    command_events: &RefCell<Option<Vec<SanitizedCommandActivationTransport>>>,
    context_menu_events: &RefCell<Option<Vec<SanitizedContextMenuActivationTransport>>>,
    forwarder: &mut Forwarder,
) -> Result<
    SanitizedDocumentRootEventForwardingReceipt,
    SanitizedDocumentRootEventForwardError<Forwarder::Error>,
>
where
    Forwarder: SanitizedDocumentRootEventForwarder,
{
    let mut bridge = RootEventForwarderBridge {
        forwarder,
        tab_closed_events,
        search_events,
        command_events,
        context_menu_events,
        tab_event_count: 0,
        tab_event_fingerprint: String::new(),
        search_event_count: 0,
        search_event_fingerprint: String::new(),
        command_event_count: 0,
        command_event_fingerprint: String::new(),
        context_menu_event_count: 0,
        context_menu_event_fingerprint: String::new(),
    };
    let receipt = output
        .events()
        .forward_once(&mut bridge)
        .map_err(map_forward_error)?;
    Ok(SanitizedDocumentRootEventForwardingReceipt::from_root(
        receipt,
        &bridge.tab_event_fingerprint,
        bridge.tab_event_count,
        &bridge.search_event_fingerprint,
        bridge.search_event_count,
        &bridge.command_event_fingerprint,
        bridge.command_event_count,
        &bridge.context_menu_event_fingerprint,
        bridge.context_menu_event_count,
    ))
}

fn map_forward_error<E>(
    error: EguiTextCommandSurfaceRootEventBatchForwardError<RootEventForwarderBridgeError<E>>,
) -> SanitizedDocumentRootEventForwardError<E> {
    match error {
        EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed => {
            SanitizedDocumentRootEventForwardError::AlreadyConsumed
        }
        EguiTextCommandSurfaceRootEventBatchForwardError::GlobalAuthorizationRequired
        | EguiTextCommandSurfaceRootEventBatchForwardError::GlobalAuthorizationFailed => {
            SanitizedDocumentRootEventForwardError::StaleFrame
        }
        EguiTextCommandSurfaceRootEventBatchForwardError::Forwarder(error) => match error {
            RootEventForwarderBridgeError::InconsistentTabEventBatch => {
                SanitizedDocumentRootEventForwardError::InconsistentTabEventBatch
            }
            RootEventForwarderBridgeError::InconsistentSearchEventBatch => {
                SanitizedDocumentRootEventForwardError::InconsistentSearchEventBatch
            }
            RootEventForwarderBridgeError::InconsistentCommandEventBatch => {
                SanitizedDocumentRootEventForwardError::InconsistentCommandEventBatch
            }
            RootEventForwarderBridgeError::InconsistentContextMenuEventBatch => {
                SanitizedDocumentRootEventForwardError::InconsistentContextMenuEventBatch
            }
            RootEventForwarderBridgeError::Forwarder(error) => {
                SanitizedDocumentRootEventForwardError::Forwarder(error)
            }
        },
    }
}

#[cfg(test)]
#[path = "sanitized_document_root_transport_inline_tests.rs"]
mod tests;

#[path = "sanitized_document_root_transport/forwarding.rs"]
mod forwarding;
