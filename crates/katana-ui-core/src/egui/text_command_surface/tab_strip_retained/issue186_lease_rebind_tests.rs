use super::*;
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupTarget, TabStripProjection,
    TabStripProjectionLease, TabStripTabDescriptor, TabStripTabTarget, TabStripText,
};
use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig};
use std::sync::Arc;

fn state_with_projection(projection: TabStripProjection) -> TabStripRetainedState {
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    TabStripRetainedState::from_lease(TabStripProjectionLease::new(projection), catalog, config)
        .expect("retained state must accept the host projection")
}

#[test]
fn host_projection_update_rebinds_an_open_tab_menu_by_target_after_reparenting() {
    let correlation = TabStripCorrelation::from_opaque_bytes(b"issue-186-lease-rebind");
    let tab = TabStripTabTarget::from_opaque_bytes(b"reparented-tab");
    let group = TabStripGroupTarget::from_opaque_bytes(b"original-parent");
    let initial = TabStripProjection::new(1, correlation.copy_for_route()).group(
        TabStripGroupDescriptor::new(group, TabStripText::new("Original parent")).tab(
            TabStripTabDescriptor::new(tab.copy_for_route(), TabStripText::new("Reparented")),
        ),
    );
    let mut state = state_with_projection(initial);
    state.overlay = TabStripOverlayState::TabMenu {
        path: "root-group-0-tab-0".to_owned(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
    };

    let updated = TabStripProjection::new(2, correlation).tab(TabStripTabDescriptor::new(
        tab,
        TabStripText::new("Reparented"),
    ));
    state
        .synchronize_lease(TabStripProjectionLease::new(updated))
        .expect("host projection update must preserve the menu target");

    assert!(matches!(
        state.overlay,
        TabStripOverlayState::TabMenu { ref path, .. } if path == "root-tab-0"
    ));
}
