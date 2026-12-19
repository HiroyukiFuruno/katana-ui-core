#[cfg(any(test, feature = "storybook-artifacts"))]
#[path = "batch_observation.rs"]
mod observation;

use super::super::super::source_address_projection_lease::SourceAddressSubmissionPortHandle;

use super::dispatcher::RootEventFingerprint;

use super::{
    EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootEventBatchForwardError,
    EguiTextCommandSurfaceRootEventCommandDetachError,
    EguiTextCommandSurfaceRootEventForwardingReceipt,
    EguiTextCommandSurfaceRootEventSearchDetachError, EguiTextCommandSurfaceRootEventTransport,
    KucRootEventBatchForwarder, RootEventPayload,
};

use crate::molecule::command_chrome::{
    CommandChromeSearchEvent, CommandChromeToolbarEvent, FloatingCommandToolbarEvent,
};

use std::cell::{Cell, RefCell};

#[path = "batch/command_detach_events.rs"]
mod command_detach_events;

#[path = "batch/events_has_detach.rs"]
mod events_has_detach;
