use super::super::{
    accessibility::DiagnosticsAccessibility,
    identity::DiagnosticsTargetIdentity,
    types::{
        DiagnosticsListPaintPlan, DiagnosticsListStyle, EguiDiagnosticsListError,
        EguiDiagnosticsListOutput,
    },
};

use super::EguiDiagnosticsListAdapter;

use crate::molecule::{
    DiagnosticsGroupBy, DiagnosticsList, DiagnosticsListAction, DiagnosticsListRenderSnapshot,
};

pub(super) struct DiagnosticsControl<'a> {
    pub(super) bounds: egui::Rect,
    pub(super) kind: &'a str,
    pub(super) key: &'a str,
    pub(super) label: &'a str,
    pub(super) action: Option<DiagnosticsListAction>,
}

#[path = "controls/render_bulk_controls.rs"]
mod render_bulk_controls;

#[path = "controls/controls_render.rs"]
mod controls_render;
