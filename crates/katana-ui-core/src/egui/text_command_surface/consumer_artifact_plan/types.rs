//! Consumer-defined full-editor artifacts without consumer-owned input or rendering.
use super::super::EguiTextCommandSurfaceHostRoot;

use std::path::PathBuf;

pub(super) const SCHEMA_VERSION: u16 = 1;

pub(super) const MULTI_STAGE_SCHEMA_VERSION: u16 = 2;

pub(super) const MAX_LEAF_IDENTIFIER_LENGTH: usize = 256;

/// KUC-owned generic interaction categories accepted by artifact plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenericInteractionClass {
    TextInput,
    ImeCommit,
    Selection,
    Scroll,
    ToolbarActivation,
    FloatingToolbar,
    Search,
    ContextMenu,
    AccessibilityActivation,
    /// Activates the diagnostics scope whose opaque key is the binding's action target.
    DiagnosticsScopeActivation,
    ViewportResize,
    Clipboard,
}

/// Key route for an artifact Search stage after KUC focuses its query input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsumerArtifactSearchNavigationKey {
    Enter,
    ArrowDown,
    ShiftEnter,
    ArrowUp,
}

/// KUC-owned generic effect categories. They deliberately carry no host semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenericEffectClass {
    NoHostEffect,
    /// Requires a generic opaque event-transport forwarder, which artifact plans do not expose.
    OpaqueForwarding,
}

/// Opaque consumer leaf identifier used only to bind a KUC-issued artifact stage.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConsumerArtifactLeafId(String);

pub use stage_binding::ConsumerArtifactStageBinding;

/// Versioned input to the KUC artifact issuer.
pub struct ConsumerArtifactPlanV1 {
    schema_version: u16,
    initial_revision: u64,
    bindings: Vec<ConsumerArtifactStageBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsumerArtifactPlanError {
    UnsupportedSchemaVersion(u16),
    UnsupportedEffectClass(GenericEffectClass),
    EmptyPlan,
    InvalidLeafId,
    DuplicateLeaf(String),
    RevisionOverflow,
    StaleRevision {
        stage: usize,
        expected: u64,
        actual: u64,
    },
    StageAlreadyConsumed(usize),
    IncompleteStageSequence,
    SearchNavigationRequiresSearchStage,
    StageExecutionFailed(usize),
    PlanComplete,
    TokenRootMismatch,
    Root(String),
    ExistingMedia(PathBuf),
    MissingFrame,
    Artifact(String),
    InvalidPng(PathBuf),
    UnicodeEvidence(String),
    ReceiptReuse,
    ReceiptCrossBind,
    UnsupportedClipboardBinding,
    ClipboardPortRequired,
    ClipboardPort(String),
    StaleClipboardResponse,
}

mod clipboard;

mod evidence;
mod evidence_accessors;

mod execution;

mod execution_error;

mod execution_frame;

mod issuer;

mod multi_stage_plan;

mod receipt;

mod stage_binding;

mod stage_interactions;

mod support;

#[cfg(test)]
mod tests;

mod text_interactions;

mod unicode_evidence;

pub use clipboard::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactClipboardPort,
    ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardReceipt,
    ConsumerArtifactClipboardRequest, ConsumerArtifactClipboardResponse,
};

pub use evidence::ConsumerArtifactEvidence;

pub use execution::IssuedConsumerArtifactPlan;

pub use execution_error::ConsumerArtifactPlanExecutionError;

pub use issuer::ConsumerArtifactPlanIssuer;

pub use multi_stage_plan::ConsumerArtifactPlanV2;

pub use receipt::ConsumerArtifactForwardingReceipt;

#[path = "types/consumer_artifact_plan_v1.rs"]
mod consumer_artifact_plan_v1;

#[path = "types/artifact_consumer_error.rs"]
mod artifact_consumer_error;
#[cfg(test)]
use artifact_consumer_error::format_artifact_error;
