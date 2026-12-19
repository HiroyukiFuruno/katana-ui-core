#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_surface::{
    EguiTextSurfaceAdapter, TextSurfacePaintStyle, TextSurfaceRasterStyle,
};

#[cfg(feature = "native-ime-evidence")]
use katana_ui_core::render_model::UiStateId;

use katana_ui_core::render_model::UiTextSpan;

use katana_ui_core::text_raster::PlatformTextRasterConfig;

use katana_ui_core::text_surface::{
    TextSurface, TextSurfaceFrameRecord, TextSurfacePresentation, TextSurfaceProps,
    TextSurfaceScrollAlignment, TextSurfaceScrollRequest, TextSurfaceScrollRequestToken,
    TextSurfaceScrollTarget, TextSurfaceViewport,
};

use katana_ui_core::theme::{FontFamily, FontToken};

#[cfg(feature = "native-ime-evidence")]
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceHostRootFrame,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
    KucRootEventBatchContext, TextCommandSurfaceStyle,
};

#[cfg(feature = "native-ime-evidence")]
use katana_ui_core::text_surface::TextSurfaceEvent;

#[cfg(feature = "native-ime-evidence")]
use std::{cell::Cell, rc::Rc};

#[cfg(feature = "native-ime-evidence")]
struct HostForwarder;

#[path = "egui_text_texture_limit_issue_contract/host.rs"]
mod host;
#[cfg(feature = "native-ime-evidence")]
use host::{host_frame, host_lease};

#[path = "egui_text_texture_limit_issue_contract/limit_texture_text.rs"]
mod limit_texture_text;
use limit_texture_text::{assert_texture_limit, render};

#[path = "egui_text_texture_limit_issue_contract/host_root_observation_drives.rs"]
mod host_root_observation_drives;
