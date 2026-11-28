//! KUC-owned root composition for a text surface and its generic command chrome.

pub(crate) mod accesskit_evidence;
pub(crate) mod accesskit_projection;
mod artifact;
mod breadcrumb_render;
mod composition;
#[cfg(feature = "storybook-artifacts")]
mod consumer_artifact_plan;
mod context_menu;
mod context_menu_enabled_resolver;
mod editor_preview_scroll;
mod editor_viewport_projection_lease;
mod editor_viewport_render;
mod host_root;
mod model;
mod navigation_paint;
mod navigation_projection;
mod ordered_history_port;
mod preview_controls_projection;
mod preview_controls_render;
mod preview_controls_state;
mod preview_observation;
mod preview_outline_render;
mod preview_outline_scroll;
#[path = "text_command_surface/root.rs"]
mod root;
mod sanitized_document_root;
mod scenario;
mod scenario_session;
mod selection_dialog;
mod source_address_projection_lease;
mod status_diagnostics_projection_lease;
mod synchronization;
mod tab_strip_projection_lease;
mod tab_strip_proposal_port;
mod tab_strip_retained;
mod tab_strip_route_table;
mod tab_strip_text_raster;
mod text_command_surface_style_factory;
mod types;
mod unicode_evidence;

pub use crate::molecule::command_chrome::SearchNavigationFocusScope;
pub use artifact::EguiTextCommandSurfaceArtifactError;
#[cfg(feature = "storybook-artifacts")]
pub use consumer_artifact_plan::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactClipboardPort,
    ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardReceipt,
    ConsumerArtifactClipboardRequest, ConsumerArtifactClipboardResponse, ConsumerArtifactEvidence,
    ConsumerArtifactForwardingReceipt, ConsumerArtifactLeafId, ConsumerArtifactPlanError,
    ConsumerArtifactPlanExecutionError, ConsumerArtifactPlanIssuer, ConsumerArtifactPlanV1,
    ConsumerArtifactPlanV2, ConsumerArtifactSearchNavigationKey, ConsumerArtifactStageBinding,
    GenericEffectClass, GenericInteractionClass, IssuedConsumerArtifactPlan,
};
pub(crate) use context_menu_enabled_resolver::ContextMenuEnabledResolver;
pub use editor_viewport_projection_lease::{
    EditorViewportProjectionError, EditorViewportProjectionLease,
};
pub use host_root::{
    EguiTextCommandSurfaceCommandFamilyProjection, EguiTextCommandSurfaceHostProjectionEncoder,
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceHostRoot,
    EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceHostRootRecord,
    EguiTextCommandSurfaceHostRootRecordDimensions, EguiTextCommandSurfaceHostTargetToken,
    EguiTextCommandSurfacePresentationToken, EguiTextCommandSurfaceRootFactory,
    EguiTextCommandSurfaceRootFactoryError, KucContextMenuEnabledResolverError,
    KucLiveUnicodeObservation, KucUiSelectionAvailability, KucUiSelectionObservation,
    KucUiSelectionPhase, KucUiSelectionRestoreError, KucUiSelectionRestoreRequest,
    KucUiSelectionSnapshot,
};
pub use ordered_history_port::{
    KucOrderedHistoryDelivery, KucOrderedHistoryPort, KucOrderedHistoryPortError,
    KucOrderedHistoryRequest, KucOrderedHistoryResponse,
};
/// A generic, one-shot host effect deferred until root event dispatch completes.
pub use root::KucOpaqueHostEffectBatch;
/// An opaque error returned by a generic host effect boundary.
pub use root::KucOpaqueHostEffectError;
/// Routes generic root event context into an optional opaque host effect.
pub use root::KucRootEffectRouter;
/// A snapshot of generic root event metadata and child event payloads.
pub use root::KucRootEventBatchContext;
#[doc(hidden)]
pub use root::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootAccessKitReference,
    EguiTextCommandSurfaceRootDimensions, EguiTextCommandSurfaceRootError,
    EguiTextCommandSurfaceRootEventBatch, EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError, EguiTextCommandSurfaceRootEventChildClass,
    EguiTextCommandSurfaceRootEventClassDispatch, EguiTextCommandSurfaceRootEventDispatchReceipt,
    EguiTextCommandSurfaceRootEventForwardingReceipt, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFrame, EguiTextCommandSurfaceRootOutput,
    KucOpaqueHostEffectAttachError, KucRootEventBatchDispatcher, KucRootEventBatchForwarder,
};
pub use root::{
    KucGlobalAction, KucGlobalActionEvent, KucGlobalActionFocusPolicy, KucGlobalActionTarget,
    KucGlobalActionsProjection, KucGlobalShortcut,
};
pub use root::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionRequestError, KucInteractionSelector, KucOpaqueClickContinuation,
    KucOpaqueClickContinuationError, KucOpaqueInteractionRequest, KucOpaqueSearchTraceContinuation,
    KucOpaqueTextSelectionContinuation, KucSearchTraceContinuationError,
    KucTextSelectionContinuationError,
};
pub use sanitized_document_root::{
    SanitizedCommandDropdownItem, SanitizedCommandGroup, SanitizedCommandItem,
    SanitizedCommandProjection, SanitizedCommandTarget, SanitizedContextMenuCapabilityRejection,
    SanitizedContextMenuItem, SanitizedContextMenuProjection,
    SanitizedContextMenuProjectionBuilder, SanitizedContextMenuTarget, SanitizedDocumentRoot,
    SanitizedDocumentRootEventDispatchError, SanitizedDocumentRootEventForwardError,
    SanitizedDocumentRootEventForwarder, SanitizedDocumentRootEventForwardingReceipt,
    SanitizedDocumentRootEventTransport, SanitizedDocumentRootFactory,
    SanitizedDocumentRootFactoryError, SanitizedDocumentRootFrame, SanitizedDocumentRootIdentity,
    SanitizedDocumentRootInput, SanitizedDocumentRootRecord, SanitizedDocumentRootRecordDimensions,
    SanitizedDocumentRootStyleKey, SanitizedSearchCapabilityRejection,
    SanitizedSearchControlPresentation, SanitizedSearchLocalizedPresentation,
    SanitizedSearchOperationPresentation, SanitizedSearchOperationSlot, SanitizedSearchProjection,
    SanitizedSearchProjectionBuildError, SanitizedSearchProjectionBuilder,
    SanitizedSearchResultSummaryPresentation, SanitizedSearchTarget, SanitizedSearchTextOperation,
    SanitizedSearchTextPresentation, SanitizedSearchUnavailablePresentation,
    SanitizedSearchUnitOperation, SanitizedTab, SanitizedTabCapabilities,
    SanitizedTabClosePresentation, SanitizedTabGroup, SanitizedTabGroupCapabilities,
    SanitizedTabGroupTarget, SanitizedTabProjection, SanitizedTabTarget,
};
pub use scenario::{
    FullTextCommandSurfaceMotionFrame, FullTextCommandSurfaceMotionPlan,
    FullTextCommandSurfaceMotionPlanError, FullTextCommandSurfaceRawInputStage,
    FullTextCommandSurfaceScenario, FullTextCommandSurfaceScenarioError,
    FullTextCommandSurfaceScenarioFactory, FullTextCommandSurfaceScenarioId,
    KucOpaqueMotionContinuation, KucOpaqueMotionContinuationError,
};
pub use scenario_session::FullTextCommandSurfaceScenarioSession;
pub use selection_dialog::{
    FileSelectionItem, FileSelectionProjection, KucDialogControls, KucDialogTarget,
    SearchFilterValidity, SearchHighlightProjection, SearchHighlightProjectionError,
    SearchModePresentation, SearchQueryArrowKeyPolicy, SearchQueryHistoryDirection,
    SearchResultMode, SearchResultOption, SearchResultProjection, SearchResultRow,
    SelectionDialogEvent, SelectionDialogOperation, SelectionDialogProjection,
    SelectionDialogProjectionError, SelectionDialogProjectionLease,
};
pub use source_address_projection_lease::{
    SourceAddressProjectionLease, SourceAddressSubmissionPort, SourceAddressSubmissionPortError,
};
pub use status_diagnostics_projection_lease::StatusDiagnosticsProjectionLease;
pub use tab_strip_projection_lease::{
    TabStripContextMenuPresentation, TabStripControlPresentation, TabStripCorrelation,
    TabStripDropPolicy, TabStripGroupCapabilities, TabStripGroupColorPresentation,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripNavigationPresentation, TabStripProjection,
    TabStripProjectionLease, TabStripRenamePolicy, TabStripScrollPresentation,
    TabStripSurfaceCapabilities, TabStripSwatchDescriptor, TabStripSwatchTarget,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};
pub use tab_strip_proposal_port::{
    TabStripGroupPlacement, TabStripInlineRenameStarted, TabStripProposal, TabStripProposalBatch,
    TabStripProposalOperation, TabStripProposalOrigin, TabStripProposalPort,
    TabStripProposalPortError, TabStripProposalPortHandle, TabStripTabPlacement,
};
pub use tab_strip_text_raster::{TabStripTextRaster, TabStripTextRasterizer};
#[doc(hidden)]
pub use types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceChild,
    EguiTextCommandSurfaceError, EguiTextCommandSurfaceFloatingPresentation,
    EguiTextCommandSurfaceOutput, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceSearchPresentation, TextCommandSurfaceStyle,
};
pub use unicode_evidence::{
    CONTROL_STAR_TEXT, IME_COMMIT_TEXT, IME_PREEDIT_TEXT, KucAccessKitNodeObservation, KucBounds,
    KucCaretObservation, KucHitTestObservation, KucImeTraceEvidence, KucRgbaCropEvidence,
    KucUnicodeColorGlyphEvidence, KucUnicodeColorGlyphEvidenceBuilder,
    KucUnicodeColorGlyphEvidenceCapture, KucUnicodeColorGlyphEvidenceError,
    KucUnicodeColorGlyphEvidenceInput, KucUnicodeColorGlyphEvidenceOptions,
    KucUnicodeColorGlyphEvidenceProfile, STAR_TEXT, UNICODE_EVIDENCE_SCHEMA,
    UNICODE_EVIDENCE_SCHEMA_VERSION, ZWJ_TEXT,
};

#[cfg(feature = "native-ime-evidence")]
pub use unicode_evidence::{KucNativeUnicodeEvidenceFrame, KucNativeUnicodeEvidenceSession};

pub use navigation_projection::{
    BreadcrumbProjectionLease, NavigationActionPort, NavigationEntry, NavigationPortError,
    NavigationTarget,
};

pub use preview_controls_projection::{PreviewControlsProjectionLease, PreviewOperation};

#[cfg(test)]
#[path = "text_command_surface/protocol_metadata_tests.rs"]
mod protocol_metadata_tests;
