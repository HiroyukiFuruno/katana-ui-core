use super::*;

use crate::atom::TextArea;

#[cfg(target_os = "linux")]
use crate::egui::context_menu::{ContextMenuPresentation, ContextMenuPresentationItem};

#[cfg(target_os = "linux")]
use crate::egui::text_command_surface::EguiTextCommandSurfaceFloatingPresentation;

#[cfg(target_os = "linux")]
use crate::egui::text_command_surface::EguiTextCommandSurfaceSearchPresentation;

use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostTargetToken, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfacePresentationToken, TextCommandSurfaceStyle,
};

#[cfg(target_os = "linux")]
use crate::molecule::command_chrome::{
    CommandChromeAction, CommandChromeCapability, CommandChromeSearchPresentation,
    CommandChromeText, CommandChromeToolbarPresentation, FloatingCommandToolbarVisibility,
    SearchControlCapabilities, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};

#[cfg(target_os = "linux")]
use crate::molecule::structured::{ReplaceMode, SearchOptions};

#[cfg(target_os = "linux")]
use crate::render_model::UiStateId;

use crate::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

use std::time::{SystemTime, UNIX_EPOCH};

const TEST_SURFACE_WIDTH: u32 = 320;

const TEST_SURFACE_HEIGHT: u32 = 180;

mod execution;

mod support;

#[path = "tests_model/presentation_search.rs"]
mod presentation_search;
use presentation_search::presentation;
#[cfg(target_os = "linux")]
pub(super) use presentation_search::semantic_presentation;
pub(super) use presentation_search::temp_dir;

#[path = "tests_model/binding_complete_encoder.rs"]
mod binding_complete_encoder;
pub(super) use binding_complete_encoder::{
    binding, binding_from_encoder_with_interaction, complete_bindings, token,
};
#[cfg(target_os = "linux")]
pub(super) use binding_complete_encoder::{binding_from_encoder, complete_semantic_bindings};
