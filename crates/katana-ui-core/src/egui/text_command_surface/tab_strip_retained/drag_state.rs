use super::{
    TabStripGroupTarget, TabStripIcon, TabStripTabDescriptor, TabStripTabPlacement,
    TabStripTabTarget, TabStripText, drag_origin, tab_strip_projection_lease,
    tab_strip_proposal_port,
};

pub(super) struct TabStripIconControl<'a> {
    pub(super) icon: TabStripIcon,
    pub(super) presentation: &'a tab_strip_projection_lease::TabStripControlPresentation,
    pub(super) enabled: bool,
    pub(super) path: &'a str,
}

pub(super) struct TabStripDragState {
    pub(super) source: TabStripTabTarget,
    pub(super) origin: Option<drag_origin::TabStripDragOrigin>,
    pub(super) label: TabStripText,
    pub(super) pointer: egui::Pos2,
    pub(super) center_offset_x: f32,
    pub(super) ghost_width: f32,
}

pub(super) struct TabStripGroupDragState {
    pub(super) source: TabStripGroupTarget,
    pub(super) label: TabStripText,
    pub(super) pointer: egui::Pos2,
}

pub(super) struct TabStripResolvedGroupDrop {
    pub(super) destination: tab_strip_proposal_port::TabStripGroupPlacement,
    pub(super) indicator: egui::Rect,
}

pub(super) enum TabStripDropCandidateKind {
    Tab(TabStripTabTarget),
    Group(TabStripGroupTarget),
}

pub(super) struct TabStripDropCandidate {
    pub(super) bounds: egui::Rect,
    pub(super) kind: TabStripDropCandidateKind,
}

pub(super) struct TabStripResolvedDrop {
    pub(super) destination: TabStripTabPlacement,
    pub(super) indicator: egui::Rect,
}

pub(super) struct TabStripTrailingControl<'a> {
    pub(super) tab: &'a TabStripTabDescriptor,
    pub(super) presentation: &'a tab_strip_projection_lease::TabStripControlPresentation,
    pub(super) path: String,
}
