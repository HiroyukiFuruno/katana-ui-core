//! Child mounting and output accumulation during one composition pass.
use super::super::{
    EditorViewportProjectionLease,
    tab_strip_retained::{TabStripRetainedState, TabStripRootOutput},
};

use super::layout::{CompositionLayout, CompositionPresence};

use super::{
    EguiTextCommandSurface, EguiTextCommandSurfaceAdapter, EguiTextCommandSurfaceError,
    EguiTextCommandSurfaceOutput, RootChildOutputs, TextCommandSurfaceStyle,
};

use crate::egui::text_surface::{EguiTextSurfaceOutput, OrderedKeyboardInput};

use crate::molecule::{DiagnosticsList, StatusBar};

use crate::text_surface::TextSurfaceEvent;

pub(super) struct CompositionMounts<'a> {
    pub tab_strip: Option<&'a mut TabStripRetainedState>,
    pub status_bar: Option<&'a mut StatusBar>,
    pub diagnostics_list: Option<&'a mut DiagnosticsList>,
    pub editor_viewport: Option<&'a mut EditorViewportProjectionLease>,
}

pub(super) struct CompositionFrame<'a> {
    layout: CompositionLayout,
    mounts: CompositionMounts<'a>,
    text_rect: egui::Rect,
    preview_rect: Option<(egui::Rect, &'a mut EditorViewportProjectionLease)>,
    tab_strip: Option<TabStripRootOutput>,
    children: RootChildOutputs,
}

#[path = "frame/header.rs"]
mod header;

#[path = "frame/begin.rs"]
mod begin;
