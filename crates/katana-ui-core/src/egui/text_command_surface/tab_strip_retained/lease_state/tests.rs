use super::*;
use crate::egui::text_command_surface::{
    TabStripCorrelation, TabStripGroupCapabilities, TabStripGroupDescriptor, TabStripGroupTarget,
    TabStripTabCapabilities, TabStripTabDescriptor, TabStripText,
};

fn projection() -> (
    TabStripProjection,
    TabStripTabTarget,
    TabStripTabTarget,
    TabStripTabTarget,
    TabStripTabTarget,
) {
    let root_tab = TabStripTabTarget::from_opaque_bytes(b"root-tab");
    let direct_tab = TabStripTabTarget::from_opaque_bytes(b"direct-tab");
    let nested_tab = TabStripTabTarget::from_opaque_bytes(b"nested-tab");
    let grandchild_tab = TabStripTabTarget::from_opaque_bytes(b"grandchild-tab");
    let projection =
        TabStripProjection::new(1, TabStripCorrelation::from_opaque_bytes(b"helper-tests"))
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"parent"),
                    TabStripText::new("parent"),
                )
                .tab(
                    TabStripTabDescriptor::new(direct_tab.clone(), TabStripText::new("direct"))
                        .capabilities(TabStripTabCapabilities::new().draggable(true)),
                )
                .group(
                    TabStripGroupDescriptor::new(
                        TabStripGroupTarget::from_opaque_bytes(b"child"),
                        TabStripText::new("child"),
                    )
                    .tab(TabStripTabDescriptor::new(
                        grandchild_tab.clone(),
                        TabStripText::new("grandchild"),
                    )),
                ),
            )
            .tab(TabStripTabDescriptor::new(
                root_tab.clone(),
                TabStripText::new("root"),
            ));
    (projection, root_tab, direct_tab, nested_tab, grandchild_tab)
}

#[test]
fn tab_overlay_path_helpers_follow_mixed_nested_and_fallback_layouts() {
    let (projection, root_tab, direct_tab, _nested_tab, grandchild_tab) = projection();
    assert_eq!(
        tab_target_for_path(&projection, "root-tab-0"),
        Some(root_tab.clone())
    );
    assert_eq!(
        tab_target_for_path(&projection, "root-group-0-tab-0"),
        Some(direct_tab.clone())
    );
    assert_eq!(
        tab_target_for_path(&projection, "root-group-0-group-0-tab-0"),
        Some(grandchild_tab.clone())
    );
    assert_eq!(
        tab_path_for_target(&projection, &root_tab),
        Some("root-tab-0".to_owned())
    );
    assert_eq!(
        tab_path_for_target(&projection, &grandchild_tab),
        Some("root-group-0-group-0-tab-0".to_owned())
    );
    assert_eq!(
        tab_draggable_for_target(&projection, &root_tab),
        Some(false)
    );
    assert_eq!(
        tab_draggable_for_target(&projection, &direct_tab),
        Some(true)
    );
    assert_eq!(
        tab_draggable_for_target(&projection, &grandchild_tab),
        Some(false)
    );
    let missing = TabStripTabTarget::from_opaque_bytes(b"missing");
    assert!(tab_path_for_target(&projection, &missing).is_none());
    assert!(tab_draggable_for_target(&projection, &missing).is_none());
    assert!(tab_target_for_path(&projection, "root-group-9-tab-0").is_none());

    assert_fallback_paths(
        projection,
        &root_tab,
        &direct_tab,
        &grandchild_tab,
        &missing,
    );

    assert_collapsed_group_hides_draggable_tab(&direct_tab);
}
fn assert_fallback_paths(
    projection: TabStripProjection,
    root_tab: &TabStripTabTarget,
    direct_tab: &TabStripTabTarget,
    grandchild_tab: &TabStripTabTarget,
    missing: &TabStripTabTarget,
) {
    let mut fallback = projection;
    fallback.root_items.clear();
    assert_eq!(
        tab_path_for_target(&fallback, root_tab),
        Some("root-tab-0".to_owned())
    );
    assert_eq!(tab_draggable_for_target(&fallback, root_tab), Some(false));
    assert_eq!(
        tab_draggable_for_target(&fallback, grandchild_tab),
        Some(false)
    );
    assert_eq!(
        tab_target_for_path(&fallback, "root-tab-0"),
        Some(root_tab.clone())
    );
    assert_eq!(
        tab_target_for_path(&fallback, "root-group-0-tab-0"),
        Some(direct_tab.clone())
    );
    assert_eq!(
        tab_path_for_target(&fallback, direct_tab),
        Some("root-group-0-tab-0".to_owned())
    );
    assert_eq!(tab_draggable_for_target(&fallback, direct_tab), Some(true));
    assert_eq!(
        tab_path_for_target(&fallback, grandchild_tab),
        Some("root-group-0-group-0-tab-0".to_owned())
    );
    assert!(tab_target_for_path(&fallback, "root-group-9-tab-0").is_none());
    assert!(tab_path_for_target(&fallback, missing).is_none());
    assert!(tab_draggable_for_target(&fallback, missing).is_none());

    fallback.root_items = vec![TabStripRootItem::Tab(usize::MAX)];
    assert!(tab_target_for_path(&fallback, "root-tab-0").is_none());
    assert!(tab_path_for_target(&fallback, root_tab).is_none());
    assert!(tab_draggable_for_target(&fallback, root_tab).is_none());
    fallback.root_items = vec![TabStripRootItem::Group(usize::MAX)];
    assert!(tab_draggable_for_target(&fallback, direct_tab).is_none());
}
fn assert_collapsed_group_hides_draggable_tab(direct_tab: &TabStripTabTarget) {
    let collapsed =
        TabStripProjection::new(2, TabStripCorrelation::from_opaque_bytes(b"collapsed")).group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"collapsed-group"),
                TabStripText::new("collapsed"),
            )
            .capabilities(TabStripGroupCapabilities::new().collapsed(true))
            .tab(
                TabStripTabDescriptor::new(direct_tab.clone(), TabStripText::new("hidden"))
                    .capabilities(TabStripTabCapabilities::new().draggable(true)),
            ),
        );
    assert!(tab_draggable_for_target(&collapsed, direct_tab).is_none());
}

#[test]
fn rebind_keeps_allowed_group_drag_and_never_reopens_a_dismissed_tab_menu() {
    use super::super::TabStripGroupDragState;
    use crate::text_raster::{PlatformFontCatalog, PlatformTextRasterConfig};
    use std::sync::Arc;

    let target = TabStripGroupTarget::from_opaque_bytes(b"drag");
    let tab = TabStripTabTarget::from_opaque_bytes(b"tab");
    let lease = |revision| {
        let view = TabStripProjection::new(revision, TabStripCorrelation::from_opaque_bytes(b"c"))
            .group(
                TabStripGroupDescriptor::new(target.clone(), TabStripText::new("G"))
                    .capabilities(TabStripGroupCapabilities::new().draggable(true)),
            )
            .tab(TabStripTabDescriptor::new(
                tab.clone(),
                TabStripText::new("T"),
            ));
        TabStripProjectionLease::new(view)
    };
    let config = PlatformTextRasterConfig::default();
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let mut state = TabStripRetainedState::from_lease(lease(1), catalog, config).unwrap();
    state.group_drag = Some(TabStripGroupDragState {
        source: target.clone(),
        label: TabStripText::new("G"),
        pointer: egui::Pos2::ZERO,
    });
    state.synchronize_lease(lease(2)).unwrap();
    assert_eq!(state.group_drag.as_ref().unwrap().source, target);
    state.rebind_overlay(Some(tab), None, false);
    assert!(matches!(state.overlay, TabStripOverlayState::Closed));
}
