use super::super::super::{TabStripOverlayState, TabStripRenameDraft, TabStripRetainedState};
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupDescriptor, TabStripGroupPopupPresentation,
    TabStripGroupTarget, TabStripProjection, TabStripProjectionLease, TabStripText,
};
use std::sync::Arc;

fn state_with_group(target: &TabStripGroupTarget) -> TabStripRetainedState {
    let projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr")).group(
            TabStripGroupDescriptor::new(target.clone(), TabStripText::new("group")),
        );
    let config = crate::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    TabStripRetainedState::from_lease(TabStripProjectionLease::new(projection), catalog, config)
        .expect("state")
}

#[test]
fn group_rebind_leaves_a_non_group_overlay_untouched() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"group");
    let mut state = state_with_group(&target);
    state.overlay = TabStripOverlayState::TabMenu {
        path: "tab-menu".into(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
    };

    state.rebind_overlay(None, Some(target), false);

    assert!(matches!(
        state.overlay,
        TabStripOverlayState::TabMenu { ref path, .. } if path == "tab-menu"
    ));
}

#[test]
fn group_rebind_updates_popup_path_without_a_rename_draft() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"group");
    let mut state = state_with_group(&target);
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "obsolete-path".into(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: None,
    };

    state.rebind_overlay(None, Some(target), false);

    assert!(matches!(
        state.overlay,
        TabStripOverlayState::GroupPopup { ref path, rename: None, .. } if path == "root-group-0"
    ));
}

#[test]
fn group_rebind_closes_popup_when_the_target_is_absent() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"group");
    let mut state = state_with_group(&target);
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".into(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: None,
    };

    state.rebind_overlay(
        None,
        Some(TabStripGroupTarget::from_opaque_bytes(b"missing")),
        false,
    );

    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
}

#[test]
fn group_rebind_closes_rename_editor_when_the_placeholder_is_absent() {
    let target = TabStripGroupTarget::from_opaque_bytes(b"group");
    let projection = TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"corr"))
        .group(
            TabStripGroupDescriptor::new(target.clone(), TabStripText::new("group"))
                .popup(TabStripGroupPopupPresentation::new()),
        );
    let config = crate::text_raster::PlatformTextRasterConfig::default();
    let catalog = Arc::new(crate::text_raster::PlatformFontCatalog::new(
        config.catalog_policy(),
    ));
    let mut state = TabStripRetainedState::from_lease(
        TabStripProjectionLease::new(projection),
        catalog,
        config,
    )
    .expect("state");
    state.overlay = TabStripOverlayState::GroupPopup {
        path: "root-group-0".into(),
        anchor: egui::Pos2::ZERO,
        submenu_path: Vec::new(),
        rename: Some(Box::new(TabStripRenameDraft::new("group", "Rename"))),
    };

    state.rebind_overlay(None, Some(target), true);

    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
}
