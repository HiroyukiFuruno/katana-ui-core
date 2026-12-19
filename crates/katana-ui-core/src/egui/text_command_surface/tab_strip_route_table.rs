//! KUC-private structural routes for the retained tab-strip renderer.
//!
//! Projection descriptors carry host-issued opaque targets only while the lease
//! is consumed. Pointer and keyboard paths resolve through this table, so the
//! renderer never derives a proposal directly from a visible descriptor.
use super::tab_strip_projection_lease::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripSwatchTarget, TabStripTabTarget,
};

use super::tab_strip_proposal_port::TabStripProposalOperation;

use crate::render_model::UiRect;

use std::collections::{BTreeMap, BTreeSet, HashMap};

mod build;

mod capabilities;

mod identity;

#[cfg(test)]
#[path = "tab_strip_route_table/identity_tests.rs"]
mod identity_tests;

mod menu_routes;

#[cfg(test)]
mod menu_tests;

mod proposal;

#[cfg(test)]
#[path = "tab_strip_route_table/coverage_tests.rs"]
mod coverage_tests;

pub(super) struct TabStripRouteTable {
    correlation: TabStripCorrelation,
    routes: BTreeMap<String, TabStripRoute>,
    identities: BTreeMap<String, egui::Id>,
    blocked_paths: BTreeSet<String>,
    frame_response_paths: HashMap<egui::Id, String>,
    frame_routes: HashMap<egui::Id, TabStripFrameRoute>,
}

struct TabStripFrameRoute {
    path: String,
    bounds: UiRect,
    label: String,
    disabled: bool,
}

enum TabStripRoute {
    SelectTab(TabStripTabTarget),
    Previous,
    Next,
    OpenOverflow,
    RequestClose(TabStripTabTarget),
    CloseOthers(TabStripTabTarget),
    CloseAll,
    CloseToLeft(TabStripTabTarget),
    CloseToRight(TabStripTabTarget),
    RestoreClosed,
    Unpin(TabStripTabTarget),
    Pin(TabStripTabTarget),
    CreateGroup(TabStripTabTarget),
    MoveTabToGroup {
        tab: TabStripTabTarget,
        group: TabStripGroupTarget,
    },
    RemoveFromGroup(TabStripTabTarget),
    SetGroupCollapsed {
        group: TabStripGroupTarget,
        collapsed: bool,
    },
    RenameGroup(TabStripGroupTarget),
    RecolorGroup {
        group: TabStripGroupTarget,
        swatch: TabStripSwatchTarget,
    },
    Ungroup(TabStripGroupTarget),
    CloseGroup(TabStripGroupTarget),
}

#[cfg(test)]
#[path = "tab_strip_route_table/tests.rs"]
mod tests;

#[path = "tab_strip_route_table/response_is_known.rs"]
mod response_is_known;
use response_is_known::origin_for_path;

#[path = "tab_strip_route_table/response_proposal_register.rs"]
mod response_proposal_register;
