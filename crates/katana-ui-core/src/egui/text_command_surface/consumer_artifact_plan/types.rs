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

impl GenericInteractionClass {
    /// The complete KUC-owned full-editor sequence accepted by v1 artifact plans.
    pub const FULL_EDITOR_SEQUENCE: [Self; 10] = [
        Self::TextInput,
        Self::ImeCommit,
        Self::Selection,
        Self::Scroll,
        Self::ToolbarActivation,
        Self::FloatingToolbar,
        Self::Search,
        Self::ContextMenu,
        Self::AccessibilityActivation,
        Self::ViewportResize,
    ];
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

impl ConsumerArtifactLeafId {
    pub fn new(value: impl Into<String>) -> Result<Self, ConsumerArtifactPlanError> {
        let value = value.into();
        if value.trim().is_empty()
            || value.len() > MAX_LEAF_IDENTIFIER_LENGTH
            || value.contains('\0')
        {
            return Err(ConsumerArtifactPlanError::InvalidLeafId);
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ConsumerArtifactLeafId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_tuple("ConsumerArtifactLeafId")
            .field(&self.0)
            .finish()
    }
}

pub use stage_binding::ConsumerArtifactStageBinding;

/// Versioned input to the KUC artifact issuer.
pub struct ConsumerArtifactPlanV1 {
    schema_version: u16,
    initial_revision: u64,
    bindings: Vec<ConsumerArtifactStageBinding>,
}

impl ConsumerArtifactPlanV1 {
    #[must_use]
    pub fn new(initial_revision: u64, bindings: Vec<ConsumerArtifactStageBinding>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            initial_revision,
            bindings,
        }
    }

    /// Allows a consumer to declare its wire schema explicitly; unsupported values fail at issue.
    #[must_use]
    pub fn with_schema_version(
        schema_version: u16,
        initial_revision: u64,
        bindings: Vec<ConsumerArtifactStageBinding>,
    ) -> Self {
        Self {
            schema_version,
            initial_revision,
            bindings,
        }
    }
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

impl std::fmt::Display for ConsumerArtifactPlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        format_core_error(self, f).unwrap_or_else(|| format_artifact_error(self, f))
    }
}

fn format_core_error(
    error: &ConsumerArtifactPlanError,
    f: &mut std::fmt::Formatter<'_>,
) -> Option<std::fmt::Result> {
    Some(match error {
        ConsumerArtifactPlanError::UnsupportedSchemaVersion(value) => {
            write!(f, "unsupported consumer artifact schema version {value}")
        }
        ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::OpaqueForwarding) => {
            f.write_str("opaque forwarding is unsupported by consumer artifact plans")
        }
        ConsumerArtifactPlanError::UnsupportedEffectClass(GenericEffectClass::NoHostEffect) => {
            f.write_str("consumer artifact effect class is unsupported")
        }
        ConsumerArtifactPlanError::EmptyPlan => f.write_str("consumer artifact plan is empty"),
        ConsumerArtifactPlanError::InvalidLeafId => {
            f.write_str("consumer artifact leaf id is invalid")
        }
        ConsumerArtifactPlanError::DuplicateLeaf(value) => {
            write!(f, "duplicate consumer artifact leaf {value}")
        }
        ConsumerArtifactPlanError::RevisionOverflow => {
            f.write_str("consumer artifact revision overflow")
        }
        ConsumerArtifactPlanError::StaleRevision {
            stage,
            expected,
            actual,
        } => write!(
            f,
            "stage {stage} revision {actual} does not match expected {expected}"
        ),
        ConsumerArtifactPlanError::StageAlreadyConsumed(stage) => {
            write!(f, "consumer artifact stage {stage} was already consumed")
        }
        ConsumerArtifactPlanError::IncompleteStageSequence => {
            f.write_str("consumer artifact stages must be executed in full sequence")
        }
        ConsumerArtifactPlanError::SearchNavigationRequiresSearchStage => {
            f.write_str("search navigation requires a Search interaction stage")
        }
        ConsumerArtifactPlanError::StageExecutionFailed(stage) => {
            write!(
                f,
                "consumer artifact stage {stage} failed after root mutation"
            )
        }
        _ => return None,
    })
}

fn format_artifact_error(
    error: &ConsumerArtifactPlanError,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    match error {
        ConsumerArtifactPlanError::PlanComplete => {
            f.write_str("consumer artifact plan is complete")
        }
        ConsumerArtifactPlanError::TokenRootMismatch => {
            f.write_str("consumer artifact token does not match retained root")
        }
        ConsumerArtifactPlanError::Root(error) => {
            write!(f, "consumer artifact root failed: {error}")
        }
        ConsumerArtifactPlanError::ExistingMedia(path) => write!(
            f,
            "consumer artifact media already exists: {}",
            path.display()
        ),
        ConsumerArtifactPlanError::MissingFrame => {
            f.write_str("consumer artifact stage did not produce a frame")
        }
        ConsumerArtifactPlanError::Artifact(error) => {
            write!(f, "consumer artifact write failed: {error}")
        }
        ConsumerArtifactPlanError::InvalidPng(path) => {
            write!(f, "consumer artifact PNG is invalid: {}", path.display())
        }
        ConsumerArtifactPlanError::UnicodeEvidence(error) => {
            write!(f, "consumer artifact unicode evidence failed: {error}")
        }
        ConsumerArtifactPlanError::ReceiptReuse => {
            f.write_str("consumer artifact receipt was reused")
        }
        ConsumerArtifactPlanError::ReceiptCrossBind => {
            f.write_str("consumer artifact receipt is bound to another stage")
        }
        ConsumerArtifactPlanError::UnsupportedClipboardBinding => {
            f.write_str("clipboard operation requires a Clipboard artifact stage")
        }
        ConsumerArtifactPlanError::ClipboardPortRequired => {
            f.write_str("clipboard artifact stage requires a host clipboard port")
        }
        ConsumerArtifactPlanError::ClipboardPort(error) => {
            write!(f, "consumer artifact clipboard port failed: {error}")
        }
        ConsumerArtifactPlanError::StaleClipboardResponse => {
            f.write_str("consumer artifact clipboard response is stale or reused")
        }
        _ => unreachable!("core errors are formatted before artifact errors"),
    }
}
impl std::error::Error for ConsumerArtifactPlanError {}

mod clipboard;
mod evidence;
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
