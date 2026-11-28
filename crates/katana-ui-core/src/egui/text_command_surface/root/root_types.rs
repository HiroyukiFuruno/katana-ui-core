use super::super::artifact::EguiTextCommandSurfaceArtifactError;
use super::super::source_address_projection_lease::SourceAddressSubmissionPortHandle;
use super::super::tab_strip_retained::TabStripRetainedState;
use super::super::types::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
};
use super::interaction_locator;
use super::root_event::EguiTextCommandSurfaceRootEventBatch;
use super::root_frame::EguiTextCommandSurfaceRootFrame;
use crate::egui::artifact_compositor::{ArtifactCompositeError, ArtifactCompositeFrame};
use crate::egui::text_surface::EguiTextSurfaceOutput;

/// KUC-owned retained root that composes the generic text-command children once.
pub struct EguiTextCommandSurfaceRoot {
    pub(super) selection_dialog:
        Option<super::super::selection_dialog::SelectionDialogRetainedState>,
    pub(in super::super) surface: EguiTextCommandSurface,
    pub(super) adapter: EguiTextCommandSurfaceAdapter,
    pub(super) identity: String,
    pub(super) state_revision: u64,
    pub(super) frame_serial: u64,
    pub(super) source_address_submission_port: Option<SourceAddressSubmissionPortHandle>,
    pub(super) tab_strip: Option<TabStripRetainedState>,
    pub(super) status_bar: Option<crate::molecule::StatusBar>,
    pub(super) diagnostics_list: Option<crate::molecule::DiagnosticsList>,
    pub(crate) breadcrumb: Option<super::super::BreadcrumbProjectionLease>,
    pub(super) editor_viewport: Option<super::super::EditorViewportProjectionLease>,
    pub(crate) global_actions: Option<super::global_actions::KucGlobalActionsProjection>,
    pub(super) navigation_discard_replay: super::navigation_discard_replay::NavigationDiscardReplay,
    pub(crate) global_generation: std::rc::Rc<std::cell::Cell<u64>>,
    pub(super) global_document_focus: Option<egui::Id>,
    pub(super) global_ime_composing: bool,
    pub(crate) global_renderer: Option<super::global_action_render::KucGlobalActionsRenderer>,
    pub(in super::super) ordered_history: Option<Box<dyn super::super::KucOrderedHistoryPort>>,
    pub(in super::super) ordered_history_deliveries: Vec<super::super::KucOrderedHistoryDelivery>,
    pub(in super::super) ordered_history_selection_root: std::sync::Arc<()>,
    pub(in super::super) ordered_history_selection_visible: bool,
}

/// The only frame data exposed by the retained root.
#[derive(Debug)]
pub struct EguiTextCommandSurfaceRootOutput {
    pub(crate) preview_scroll_offset: Option<f32>,
    pub(crate) preview_back_to_top_visible: bool,
    pub(super) frame: EguiTextCommandSurfaceRootFrame,
    pub(super) events: EguiTextCommandSurfaceRootEventBatch,
    pub(crate) evidence_text: EguiTextSurfaceOutput,
    pub(crate) evidence_composite: ArtifactCompositeFrame,
    pub(crate) accesskit_evidence: Vec<super::super::accesskit_evidence::AccessKitEvidence>,
    pub(crate) accesskit_text_input_nodes:
        Vec<super::super::accesskit_projection::AccessKitTextInputNode>,
    pub(super) locator: interaction_locator::KucInteractionLocator,
    pub(super) artifact_order: Vec<super::super::types::EguiTextCommandSurfaceChild>,
    #[cfg(any(test, feature = "storybook-artifacts"))]
    pub(super) context_menu_visible: bool,
    #[cfg(test)]
    pub(crate) toolbar_record: Option<crate::egui::command_chrome::EguiCommandChromeFrameRecord>,
    #[cfg(test)]
    pub(crate) context_menu_record: Option<crate::egui::context_menu::EguiContextMenuFrameRecord>,
    #[cfg(test)]
    pub(crate) search_record:
        Option<crate::egui::command_chrome::EguiCommandChromeSearchFrameRecord>,
    #[cfg(test)]
    pub(crate) floating: Option<crate::egui::command_chrome::EguiCommandChromeFloatingOutput>,
}

/// Failure while producing the closed root frame or event batch.
#[derive(Debug)]
pub enum EguiTextCommandSurfaceRootError {
    Surface(EguiTextCommandSurfaceError),
    ContextMenuEnabledResolver(super::super::KucContextMenuEnabledResolverError),
    Artifact(EguiTextCommandSurfaceArtifactError),
    Composite(ArtifactCompositeError),
    Serialization(String),
    GlobalActionRaster(String),
}

impl From<EguiTextCommandSurfaceError> for EguiTextCommandSurfaceRootError {
    fn from(value: EguiTextCommandSurfaceError) -> Self {
        match value {
            EguiTextCommandSurfaceError::ContextMenuEnabledResolver(error) => {
                Self::ContextMenuEnabledResolver(error)
            }
            value => Self::Surface(value),
        }
    }
}

impl From<super::super::KucContextMenuEnabledResolverError> for EguiTextCommandSurfaceRootError {
    fn from(value: super::super::KucContextMenuEnabledResolverError) -> Self {
        Self::ContextMenuEnabledResolver(value)
    }
}

impl From<EguiTextCommandSurfaceArtifactError> for EguiTextCommandSurfaceRootError {
    fn from(value: EguiTextCommandSurfaceArtifactError) -> Self {
        Self::Artifact(value)
    }
}

impl From<ArtifactCompositeError> for EguiTextCommandSurfaceRootError {
    fn from(value: ArtifactCompositeError) -> Self {
        Self::Composite(value)
    }
}

impl std::fmt::Display for EguiTextCommandSurfaceRootError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Surface(error) => write!(formatter, "text-command root surface failed: {error}"),
            Self::ContextMenuEnabledResolver(error) => write!(
                formatter,
                "text-command root context-menu enabled resolver failed: {error}"
            ),
            Self::Artifact(error) => {
                write!(formatter, "text-command root artifact failed: {error}")
            }
            Self::Composite(error) => {
                write!(formatter, "text-command root composition failed: {error}")
            }
            Self::GlobalActionRaster(error) => {
                write!(formatter, "global action raster failed: {error}")
            }
            Self::Serialization(error) => {
                write!(formatter, "text-command root serialization failed: {error}")
            }
        }
    }
}

impl std::error::Error for EguiTextCommandSurfaceRootError {}
