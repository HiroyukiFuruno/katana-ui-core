use std::sync::{Arc, Mutex};

use katana_ui_core::atom::TextArea;

use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfacePresentation, EguiTextCommandSurfaceRootFactory,
    TabStripContextMenuPresentation, TabStripControlPresentation, TabStripCorrelation,
    TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupPopupPresentation,
    TabStripGroupTarget, TabStripMenuEntry, TabStripMenuOperation, TabStripProjection,
    TabStripProjectionLease, TabStripProposal, TabStripProposalOperation, TabStripProposalPort,
    TabStripProposalPortError, TabStripSwatchDescriptor, TabStripSwatchTarget,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
    TextCommandSurfaceStyle,
};

use katana_ui_core::render_model::{UiStateId, UiTextSpan};

use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

#[derive(Default, Debug)]
pub struct HostState {
    pub selected: Option<TabStripTabTarget>,
    pub closed: Vec<TabStripTabTarget>,
    pub group_order: Vec<TabStripGroupTarget>,
    pub pinned: Vec<TabStripTabTarget>,
    pub moved_tabs: Vec<(TabStripTabTarget, TabStripGroupTarget)>,
    pub removed_tabs: Vec<TabStripTabTarget>,
    pub collapsed_groups: Vec<(TabStripGroupTarget, bool)>,
    pub renamed_groups: Vec<(TabStripGroupTarget, String)>,
    pub recolored_groups: Vec<(TabStripGroupTarget, TabStripSwatchTarget)>,
    pub ungrouped: Vec<TabStripGroupTarget>,
    pub closed_groups: Vec<TabStripGroupTarget>,
    pub created_groups: Vec<TabStripTabTarget>,
    pub group_membership: Vec<(TabStripTabTarget, TabStripGroupTarget)>,
    pub tab_order: Vec<TabStripTabTarget>,
    pub active_drag: Option<TabStripTabTarget>,
    pub operations: usize,
}

#[derive(Clone)]
pub struct HostPort(pub Arc<Mutex<HostState>>);

pub fn root_with_port(
    projection: TabStripProjection,
    port: impl TabStripProposalPort + 'static,
) -> katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease_with_port(1, projection, port))
        .unwrap()
}

pub fn lease_for(
    revision: u64,
    projection: TabStripProjection,
    port: HostPort,
) -> EguiTextCommandSurfaceHostProjectionLease {
    EguiTextCommandSurfaceHostProjectionLease::new(token(revision), |_context| Ok(None))
        .with_tab_strip(TabStripProjectionLease::new(projection).with_proposal_port(port))
}

pub fn lease_with_port(
    revision: u64,
    projection: TabStripProjection,
    port: impl TabStripProposalPort + 'static,
) -> EguiTextCommandSurfaceHostProjectionLease {
    EguiTextCommandSurfaceHostProjectionLease::new(token(revision), |_context| Ok(None))
        .with_tab_strip(TabStripProjectionLease::new(projection).with_proposal_port(port))
}

#[path = "tab_host_effects/projection_popup.rs"]
mod projection_popup;
pub use projection_popup::{
    projection, projection_with_group_menu, projection_with_popup, projection_with_popup_named,
    projection_with_selectable,
};

#[path = "tab_host_effects/host.rs"]
mod host;
pub use host::{root_with_host, token};

#[path = "tab_host_effects/projection_bounds_button.rs"]
mod projection_bounds_button;
pub use projection_bounds_button::{
    button_bounds, button_bounds_all, frame, input, projection_with_draggable_tabs,
    projection_with_group_actions,
};
