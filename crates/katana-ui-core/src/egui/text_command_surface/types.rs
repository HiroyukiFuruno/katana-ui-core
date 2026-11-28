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

impl EguiTextCommandSurfaceAdapter {
    pub fn with_text_raster_config(
        config: PlatformTextRasterConfig,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        Ok(Self::with_resources(PlatformTextRasterResources::new(
            config,
        )))
    }

    pub(crate) fn with_resources(text_raster_resources: PlatformTextRasterResources) -> Self {
        let catalog = text_raster_resources.catalog();
        let metrics = Rc::new(RefCell::new(
            crate::text_raster::PlatformTextMetricsFrame::new(),
        ));
        let text = EguiTextSurfaceAdapter::with_resources_and_metrics(
            &text_raster_resources,
            Rc::clone(&metrics),
        );
        let chrome = EguiCommandChromeAdapter::with_resources_and_metrics(
            &text_raster_resources,
            UiSvgRasterConfig::default(),
            Rc::clone(&metrics),
        );
        let source_address =
            crate::egui::source_address_strip::EguiSourceAddressStripAdapter::with_resources_and_metrics(
                "source-address",
                &text_raster_resources,
                Rc::clone(&metrics),
            );
        let status_bar =
            EguiStatusBarAdapter::with_resources("root-status-bar", &text_raster_resources);
        let diagnostics_list = EguiDiagnosticsListAdapter::with_resources(
            "root-diagnostics-list",
            &text_raster_resources,
        );
        let preview_painter =
            super::navigation_paint::NavigationPainter::with_resources(&text_raster_resources);
        Self {
            text,
            chrome,
            catalog: Arc::clone(&catalog),
            text_raster_config: text_raster_resources.config().clone(),
            text_raster_resources,
            floating_selection: None,
            closed_selection: None,
            context_menu: None,
            context_target: None,
            context_menu_enabled_resolver: None,
            metrics: Rc::clone(&metrics),
            source_address,
            status_bar,
            diagnostics_list,
            preview_texture: None,
            preview_painter,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextCommandSurfaceStyle {
    pub text_raster: TextSurfaceRasterStyle,
    pub text_paint: TextSurfacePaintStyle,
    pub chrome_raster: CommandChromeRasterStyle,
    pub chrome_paint: CommandChromePaintStyle,
    pub search: EguiCommandChromeSearchStyle,
}

impl TextCommandSurfaceStyle {
    pub fn standard() -> Result<Self, EguiTextCommandSurfaceError> {
        Self::from_theme(&crate::theme::ThemeSnapshot::dark())
    }

    pub fn from_theme(
        theme: &crate::theme::ThemeSnapshot,
    ) -> Result<Self, EguiTextCommandSurfaceError> {
        super::text_command_surface_style_factory::from_theme(theme)
    }

    #[must_use]
    pub fn context_menu_raster_style(&self) -> ContextMenuRasterStyle {
        let icon = self.chrome_raster.icon_color;
        ContextMenuRasterStyle {
            font: self.chrome_raster.font.clone(),
            text_color_rgba: self.chrome_raster.text_color_rgba,
            icon_color_rgba: [icon.red, icon.green, icon.blue, icon.alpha],
            line_height_px: self.chrome_raster.line_height_px,
        }
    }

    #[must_use]
    pub const fn context_menu_paint_style(&self) -> ContextMenuPaintStyle {
        ContextMenuPaintStyle {
            background_rgba: self.chrome_paint.action_rgba,
            highlighted_rgba: self.chrome_paint.hovered_action_rgba,
            disabled_rgba: self.chrome_paint.disabled_action_rgba,
        }
    }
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

impl EguiTextCommandSurfaceOutput {
    /// 現在のプレビューの縦スクロール位置（論理ピクセル）。
    #[must_use]
    pub fn preview_scroll_offset(&self) -> Option<f32> {
        self.preview.as_ref().map(|preview| preview.scroll_offset)
    }

    #[must_use]
    pub fn preview_back_to_top_visible(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|preview| preview.back_to_top_visible)
    }

    pub(super) fn from_root(
        root_bounds: UiRect,
        text: EguiTextSurfaceOutput,
        children: RootChildOutputs,
    ) -> Self {
        Self {
            selection_dialog: None,
            navigation_submissions: Vec::new(),
            root_bounds,
            text,
            toolbar: children.toolbar,
            floating: children.floating,
            search: children.search,
            context_menu: children.context_menu,
            source_address: children.source_address,
            tab_strip: None,
            status_bar: children.status_bar,
            diagnostics_list: children.diagnostics_list,
            preview: children.preview,
            accesskit_evidence: children.accesskit_evidence,
            accesskit_text_input_nodes: children.accesskit_text_input_nodes,
            artifact_order: children.ordered_artifacts,
        }
    }

    pub(super) fn with_tab_strip(
        mut self,
        tab_strip: Option<super::tab_strip_retained::TabStripRootOutput>,
    ) -> Self {
        self.tab_strip = tab_strip;
        self
    }

    #[must_use]
    pub fn artifact_order(&self) -> &[EguiTextCommandSurfaceChild] {
        &self.artifact_order
    }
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
