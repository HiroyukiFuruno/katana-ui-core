const SEARCH_IME_KEYBOARD_TARGET: [u8; 2] = [9, 1];

const SEARCH_IME_COMMAND_TARGET: [u8; 2] = [9, 2];

const SCREEN_WIDTH: f32 = 640.0;

const SCREEN_HEIGHT: f32 = 480.0;

const FLOATING_SURFACE_HORIZONTAL_OFFSET: f32 = 8.0;

use super::super::sanitized_command_projection::SanitizedCommandCapabilityRejection;

use super::super::sanitized_context_projection::SanitizedContextMenuCapabilityRejection;

use super::super::sanitized_document_root_transport::{
    SanitizedDocumentRootEventDispatchError, SanitizedDocumentRootEventForwardError,
};

use super::super::sanitized_search_projection::{
    SanitizedSearchCapabilityRejection, SanitizedSearchControlPresentation,
    SanitizedSearchLocalizedPresentation, SanitizedSearchOperationPresentation,
    SanitizedSearchProjectionBuilder, SanitizedSearchResultSummaryPresentation,
    SanitizedSearchTarget, SanitizedSearchTextOperation, SanitizedSearchTextPresentation,
    SanitizedSearchUnavailablePresentation, SanitizedSearchUnitOperation,
};

use super::super::sanitized_tab_projection::SanitizedTabGroupTarget;

use super::super::{
    SanitizedDocumentRootFactory, SanitizedDocumentRootFactoryError, SanitizedDocumentRootFrame,
};

use crate::egui::text_command_surface::KucRootEventBatchDispatcher;

use crate::egui::text_command_surface::{
    SanitizedContextMenuItem, SanitizedContextMenuProjection,
    SanitizedContextMenuProjectionBuilder, SanitizedContextMenuTarget,
    SanitizedDocumentRootEventForwarder, SanitizedDocumentRootEventTransport,
    SanitizedDocumentRootIdentity, SanitizedDocumentRootInput, SanitizedDocumentRootStyleKey,
    SanitizedTab, SanitizedTabCapabilities, SanitizedTabClosePresentation, SanitizedTabGroup,
    SanitizedTabProjection, SanitizedTabTarget,
};

use std::cell::RefCell;

use std::rc::Rc;

struct RecordingForwarder {
    calls: usize,
    transport_debug: Option<String>,
}

struct RetainingForwarder {
    calls: usize,
    transport_debug: Option<String>,
    transport: Option<SanitizedDocumentRootEventTransport>,
}

#[derive(Default)]
struct TestRootDispatcher {
    reject_text: bool,
}

struct FailingForwarder {
    calls: usize,
}

#[path = "transport_support/forwarder_retaining_dispatch.rs"]
mod forwarder_retaining_dispatch;
