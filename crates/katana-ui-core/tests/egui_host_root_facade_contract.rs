#![cfg(feature = "egui")]

#[cfg(feature = "native-ime-evidence")]
#[path = "support/live_unicode.rs"]
mod live_unicode_support;

use katana_ui_core::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceCommandFamilyProjection, EguiTextCommandSurfaceFloatingPresentation,
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostTargetToken,
    EguiTextCommandSurfacePresentationToken, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootFactory, EguiTextCommandSurfaceRootFactoryError,
    EguiTextCommandSurfaceSearchPresentation, KucOpaqueHostEffectBatch, KucRootEventBatchContext,
    KucRootEventBatchForwarder, StatusDiagnosticsProjectionLease, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupPopupPresentation,
    TabStripGroupTarget, TabStripMenuEntry, TabStripMenuOperation, TabStripProjection,
    TabStripProjectionLease, TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget,
    TabStripText,
};

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfacePresentation, TextCommandSurfaceStyle,
};

use katana_ui_core::molecule::command_chrome::{
    CommandChromeAction, CommandChromeFamilyId, CommandChromeSearchPresentation, CommandChromeText,
    CommandChromeToolbarPresentation, FloatingCommandToolbarVisibility, SearchControlIcons,
    SearchControlStrings, SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::selection::ContextMenuItemKind;

use katana_ui_core::molecule::structured::{ReplaceMode, SearchOptions};

use katana_ui_core::molecule::{
    StatusBar, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment,
};

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceAutomaticGutterPresentation, TextSurfacePresentation, TextSurfaceProps,
    TextSurfaceViewport,
};

struct CompileOnlyForwarder;

#[path = "egui_host_root_facade_contract/host_tab_strip_group.rs"]
mod host_tab_strip_group;

#[path = "egui_host_root_facade_contract/full_root_status_projection.rs"]
mod full_root_status_projection;

#[path = "egui_host_root_facade_contract/context_host_lease.rs"]
mod context_host_lease;
use context_host_lease::{
    complex_host_context_lease, host_context_lease, host_context_presentation,
};

#[path = "egui_host_root_facade_contract/host_root_frame.rs"]
mod host_root_frame;
use host_root_frame::host_frame_with_output;

#[path = "egui_host_root_facade_contract/host.rs"]
mod host;
use host::{complex_host_context_presentation, generic_search_strings, host_frame};

#[path = "egui_host_root_facade_contract/family_render_root.rs"]
mod family_render_root;

#[path = "egui_host_root_facade_contract/public_types.rs"]
mod public_types;

#[path = "egui_host_root_facade_contract/live_unicode_observer_tracks.rs"]
mod live_unicode_observer_tracks;

#[path = "egui_host_root_facade_contract/live_unicode_observer_runtime.rs"]
mod live_unicode_observer_runtime;
