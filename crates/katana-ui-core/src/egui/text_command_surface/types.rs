//! KUC-owned public adapter types for command-surface composition.
use crate::egui::command_chrome::{
    CommandChromePaintStyle, CommandChromeRasterStyle, EguiCommandChromeAdapter,
    EguiCommandChromeFloatingOutput, EguiCommandChromeOutput, EguiCommandChromeSearchOutput,
    EguiCommandChromeSearchStyle,
};

use crate::egui::context_menu::{
    ContextMenuPaintStyle, ContextMenuPresentation, ContextMenuRasterStyle, EguiContextMenuAdapter,
    EguiContextMenuOutput,
};

use crate::egui::diagnostics_list::EguiDiagnosticsListAdapter;

use crate::egui::status_bar::EguiStatusBarAdapter;

use crate::egui::text_surface::{
    EguiTextSurfaceAdapter, EguiTextSurfaceOutput, TextSurfaceContextTargetAnchor,
    TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

use crate::molecule::command_chrome::{
    CommandChromeFamilyId, CommandChromeSearchPresentation, CommandChromeSearchStrip,
    CommandChromeToolbar, CommandChromeToolbarPresentation, FloatingCommandToolbar,
    FloatingCommandToolbarVisibility, SearchNavigationFocusScope,
};

use crate::molecule::structured::source_address_strip::SourceAddressStrip;

use crate::render_model::{UiRect, UiStateId};

use crate::svg_raster::UiSvgRasterConfig;

use crate::text_raster::{
    PlatformFontCatalog, PlatformTextRasterConfig, PlatformTextRasterResources,
};

use crate::text_surface::{TextSurface, TextSurfaceFocusRequest, TextSurfacePresentation};

use serde::{Deserialize, Serialize};

use std::cell::RefCell;

use std::rc::Rc;

use std::sync::Arc;

mod dialog;

mod error;

pub use error::EguiTextCommandSurfaceError;

/// Consumer-safe retained state for one generic text-command surface.
pub struct EguiTextCommandSurface {
    pub(crate) text: TextSurface,
    pub(crate) controlled_text_state_id: Option<UiStateId>,
    pub(crate) controlled_text_binding_initialized: bool,
    pub(crate) toolbar: Option<CommandChromeToolbar>,
    pub(crate) floating: Option<FloatingCommandToolbar>,
    pub(crate) deferred_floating_toolbar: Option<CommandChromeToolbar>,
    pub(crate) floating_visibility: FloatingCommandToolbarVisibility,
    pub(crate) floating_visibility_controlled: bool,
    pub(crate) search: Option<CommandChromeSearchStrip>,
    pub(crate) search_closed_by_interaction: bool,
    pub(crate) context_menu: Option<ContextMenuPresentation>,
    pub(crate) primary_command_family: Option<CommandChromeFamilyId>,
    pub(crate) floating_command_family: Option<CommandChromeFamilyId>,
    pub(crate) source_address: Option<SourceAddressStrip>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EguiTextCommandSurfaceFloatingPresentation {
    pub toolbar: CommandChromeToolbarPresentation,
    pub visibility: FloatingCommandToolbarVisibility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EguiTextCommandSurfaceSearchPresentation {
    pub state_id: UiStateId,
    pub label: String,
    pub value: CommandChromeSearchPresentation,
    /// Chooses whether Enter navigation is limited to Find or may be invoked from another text input.
    #[serde(default)]
    pub navigation_focus_scope: SearchNavigationFocusScope,
    /// One-shot host request for the retained query input's native focus target.
    pub query_focus_request: Option<TextSurfaceFocusRequest>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EguiTextCommandSurfacePresentation {
    pub text_state_id: Option<UiStateId>,
    pub text: TextSurfacePresentation,
    pub toolbar: Option<CommandChromeToolbarPresentation>,
    pub floating: Option<EguiTextCommandSurfaceFloatingPresentation>,
    pub search: Option<EguiTextCommandSurfaceSearchPresentation>,
    pub context_menu: Option<ContextMenuPresentation>,
}

pub struct EguiTextCommandSurfaceAdapter {
    pub(crate) catalog: Arc<PlatformFontCatalog>,
    pub(crate) text_raster_config: PlatformTextRasterConfig,
    pub(crate) text_raster_resources: PlatformTextRasterResources,
    pub(crate) text: EguiTextSurfaceAdapter,
    pub(crate) chrome: EguiCommandChromeAdapter,
    pub(crate) floating_selection: Option<(usize, usize)>,
    pub(crate) closed_selection: Option<(usize, usize)>,
    pub(crate) context_menu: Option<EguiContextMenuAdapter>,
    pub(crate) context_target: Option<TextSurfaceContextTargetAnchor>,
    pub(crate) context_menu_enabled_resolver: Option<super::ContextMenuEnabledResolver>,
    pub(crate) metrics: crate::egui::text_surface::SharedTextMetrics,
    pub(crate) source_address: crate::egui::source_address_strip::EguiSourceAddressStripAdapter,
    pub(crate) status_bar: EguiStatusBarAdapter,
    pub(crate) diagnostics_list: EguiDiagnosticsListAdapter,
    pub(crate) preview_texture: Option<(String, egui::TextureId)>,
    pub(super) preview_painter: super::navigation_paint::NavigationPainter,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextCommandSurfaceStyle {
    pub text_raster: TextSurfaceRasterStyle,
    pub text_paint: TextSurfacePaintStyle,
    pub chrome_raster: CommandChromeRasterStyle,
    pub chrome_paint: CommandChromePaintStyle,
    pub search: EguiCommandChromeSearchStyle,
}

#[derive(Debug)]
pub struct EguiTextCommandSurfaceOutput {
    pub(crate) selection_dialog: Option<super::selection_dialog::SelectionDialogOutput>,
    pub root_bounds: UiRect,
    pub text: EguiTextSurfaceOutput,
    pub toolbar: Option<EguiCommandChromeOutput>,
    pub floating: Option<EguiCommandChromeFloatingOutput>,
    pub search: Option<EguiCommandChromeSearchOutput>,
    pub context_menu: Option<EguiContextMenuOutput>,
    pub(crate) source_address: Option<SourceAddressRootOutput>,
    pub(crate) tab_strip: Option<super::tab_strip_retained::TabStripRootOutput>,
    pub(crate) status_bar: Option<crate::egui::status_bar::EguiStatusBarOutput>,
    pub(crate) diagnostics_list: Option<crate::egui::diagnostics_list::EguiDiagnosticsListOutput>,
    pub(crate) preview: Option<super::editor_viewport_render::EditorPreviewRootOutput>,
    pub(crate) navigation_submissions: Vec<super::navigation_projection::NavigationSubmission>,
    pub(crate) accesskit_evidence: Vec<super::accesskit_evidence::AccessKitEvidence>,
    pub(crate) accesskit_text_input_nodes: Vec<super::accesskit_projection::AccessKitTextInputNode>,
    artifact_order: Vec<EguiTextCommandSurfaceChild>,
}

pub(super) struct RootChildOutputs {
    pub toolbar: Option<EguiCommandChromeOutput>,
    pub floating: Option<EguiCommandChromeFloatingOutput>,
    pub search: Option<EguiCommandChromeSearchOutput>,
    pub context_menu: Option<EguiContextMenuOutput>,
    pub source_address: Option<SourceAddressRootOutput>,
    pub accesskit_evidence: Vec<super::accesskit_evidence::AccessKitEvidence>,
    pub(crate) accesskit_text_input_nodes: Vec<super::accesskit_projection::AccessKitTextInputNode>,
    pub(super) ordered_artifacts: Vec<EguiTextCommandSurfaceChild>,
    pub status_bar: Option<crate::egui::status_bar::EguiStatusBarOutput>,
    pub diagnostics_list: Option<crate::egui::diagnostics_list::EguiDiagnosticsListOutput>,
    pub preview: Option<super::editor_viewport_render::EditorPreviewRootOutput>,
}

#[derive(Debug)]
pub(crate) struct SourceAddressRootOutput {
    pub output: crate::egui::source_address_strip::EguiSourceAddressStripOutput,
    pub paint_plan: crate::egui::source_address_strip::SourceAddressPaintPlan,
}

#[path = "types/child.rs"]
mod child;

pub use child::EguiTextCommandSurfaceChild;

#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;

#[path = "types/command_surface_text.rs"]
mod command_surface_text;
