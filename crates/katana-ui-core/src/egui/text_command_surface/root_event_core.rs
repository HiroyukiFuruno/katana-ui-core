//! Opaque event-batch lifecycle for the retained root.
use super::{
    EguiTextCommandSurfaceRootEventTransport,
    root_event_contract::{KucOpaqueHostEffectBatch, KucRootEventBatchForwarder},
    root_event_fingerprint::RootEventCorrelationFingerprint,
    root_event_payload::RootEventPayload,
    root_event_types::{
        EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootEventBatchForwardError,
        EguiTextCommandSurfaceRootEventChildClass, EguiTextCommandSurfaceRootEventClassDispatch,
        EguiTextCommandSurfaceRootEventForwardingReceipt, KucOpaqueHostEffectAttachError,
        KucRootEventBatchContext, ROOT_EVENT_CHILD_CLASS_COUNT,
    },
};

use std::cell::{Cell, RefCell};

#[cfg(test)]
#[path = "root_event_core/tests.rs"]
mod tests;

#[path = "root_event_core/batch.rs"]
mod batch;

#[path = "root_event_core/class_dispatches.rs"]
mod class_dispatches;
