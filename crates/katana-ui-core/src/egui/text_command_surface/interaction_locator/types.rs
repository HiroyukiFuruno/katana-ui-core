use std::cell::RefCell;

use std::collections::HashSet;

use crate::egui::text_command_surface::accesskit_evidence::AccessKitEvidence;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KucInteractionActionClass {
    TextSurfaceContextTarget,
    GlobalActionMenu,
    GlobalAction,
    TextInput,
    Toolbar,
    FloatingToolbar,
    DropdownTrigger,
    DropdownItem,
    SearchControl,
    ContextMenuItem,
    StatusBarSegment,
    DiagnosticsScope,
    DiagnosticsSeverityFilter,
    DiagnosticsItem,
    DiagnosticsFix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KucInteractionSelector {
    pub(super) action_identity: String,
    pub(super) action_class: KucInteractionActionClass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucInteractionLocatorError {
    Missing,
    Disabled,
    Hidden,
    Ambiguous,
    Duplicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucInteractionRequestError {
    RootMismatch,
    Stale,
    Duplicate,
    AlreadyQueued,
}

/// Errors while advancing a KUC-owned physical text-selection continuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucTextSelectionContinuationError {
    Unavailable,
    RootMismatch,
    FrameDiscontinuity,
    NotApplied,
    AlreadyApplied,
    SelectionNotEstablished,
    FloatingNotVisible,
}

/// Errors while advancing a KUC-owned generic search interaction trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucSearchTraceContinuationError {
    Unavailable,
    RootMismatch,
    FrameDiscontinuity,
    NotApplied,
    AlreadyApplied,
    FocusNotEstablished,
    CloseNotApplied,
    Interaction(KucInteractionLocatorError),
    Request(KucInteractionRequestError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KucOpaqueClickContinuationError {
    RootMismatch,
    FrameDiscontinuity,
    NotApplied,
    AlreadyApplied,
    Interaction(KucInteractionLocatorError),
}

/// Opaque one-shot input generated from one current-frame action.
pub struct KucOpaqueInteractionRequest {
    pub(super) root_identity: String,
    pub(super) state_revision: u64,
    pub(super) correlation_fingerprint: String,
    pub(super) events: Vec<egui::Event>,
    pub(super) queued: bool,
}

pub struct KucOpaqueClickContinuation {
    pub(super) root_identity: String,
    pub(super) frame_serial: u64,
    pub(super) selector: KucInteractionSelector,
    pub(super) event: egui::Event,
    pub(super) phase: OpaqueClickPhase,
    pub(super) applied: bool,
}

/// Opaque one-frame step in a KUC-owned physical text-selection trace.
pub struct KucOpaqueTextSelectionContinuation {
    pub(super) root_identity: String,
    pub(super) frame_serial: u64,
    pub(super) geometry: TextSelectionGeometry,
    pub(super) phase: TextSelectionPhase,
    pub(super) requires_floating_output: bool,
    pub(super) applied: bool,
}

/// Opaque one-frame step in a KUC-owned generic search interaction trace.
pub struct KucOpaqueSearchTraceContinuation {
    pub(super) root_identity: String,
    pub(super) frame_serial: u64,
    pub(super) phase: SearchTracePhase,
    pub(super) applied: bool,
}

/// Current-frame locator. Geometry and egui identity resolution stay inside KUC.
pub struct KucInteractionLocator {
    pub(super) root_identity: String,
    pub(super) state_revision: u64,
    pub(super) frame_serial: u64,
    pub(super) correlation_fingerprint: String,
    pub(super) targets: Vec<LocatorTarget>,
    pub(super) ambiguous_bounds: Vec<crate::render_model::UiRect>,
    pub(super) hidden: HashSet<(String, KucInteractionActionClass)>,
    pub(super) requested: RefCell<HashSet<(String, KucInteractionActionClass)>>,
    pub(super) selection_geometry: Option<TextSelectionGeometry>,
    pub(super) selection_established: bool,
    pub(super) floating_visible: bool,
    pub(super) search_visible: bool,
    pub(super) search_query_focused: bool,
}

pub(super) struct LocatorTarget {
    pub(super) action_identity: String,
    pub(super) action_class: KucInteractionActionClass,
    pub(super) disabled: bool,
    pub(super) evidence: AccessKitEvidence,
}

#[derive(Clone, Copy)]
pub(super) struct TextSelectionGeometry {
    pub(super) start: egui::Pos2,
    pub(super) midpoint: egui::Pos2,
    pub(super) end: egui::Pos2,
}

pub(super) enum SearchTracePhase {
    Focus(KucOpaqueInteractionRequest),
    Preedit,
    Commit,
    Next(KucOpaqueInteractionRequest),
    Previous(KucOpaqueInteractionRequest),
    Close(KucOpaqueInteractionRequest),
    VerifyClosed,
}

#[derive(Clone, Copy)]
pub(super) enum TextSelectionPhase {
    Aim,
    Press,
    MoveToMidpoint,
    MoveToEnd,
    Release,
}

#[derive(Clone, Copy)]
pub(super) enum OpaqueClickPhase {
    Aim,
    Press,
    Release,
}

#[path = "types/kuc_error_continuation.rs"]
mod kuc_error_continuation;
