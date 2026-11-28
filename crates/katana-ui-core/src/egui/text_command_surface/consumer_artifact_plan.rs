//! Consumer-defined full-editor artifacts without consumer-owned input or rendering.

mod types;

pub use types::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactClipboardPort,
    ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardReceipt,
    ConsumerArtifactClipboardRequest, ConsumerArtifactClipboardResponse, ConsumerArtifactEvidence,
    ConsumerArtifactForwardingReceipt, ConsumerArtifactLeafId, ConsumerArtifactPlanError,
    ConsumerArtifactPlanExecutionError, ConsumerArtifactPlanIssuer, ConsumerArtifactPlanV1,
    ConsumerArtifactPlanV2, ConsumerArtifactSearchNavigationKey, ConsumerArtifactStageBinding,
    GenericEffectClass, GenericInteractionClass, IssuedConsumerArtifactPlan,
};
