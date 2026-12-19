use super::*;

#[test]
fn overlay_menu_routes_keep_parent_targets_opaque_and_reject_wrong_contexts() {
    let routes = TabStripRouteTable::from_projection(&overlay_projection());
    assert_tab_menu_routes(&routes);
    assert_group_popup_routes(&routes);
}

pub(super) fn tab_menu_fixture() -> TabStripContextMenuPresentation {
    let mut menu = TabStripContextMenuPresentation::new();
    for (label, accessibility, operation) in basic_tab_menu_actions() {
        menu = menu.entry(TabStripMenuEntry::action(
            TabStripText::new(label),
            TabStripText::new(accessibility),
            operation,
        ));
    }
    menu.entry(
        TabStripMenuEntry::submenu(
            TabStripText::new("Add to group"),
            TabStripText::new("Add tab to group"),
        )
        .child(TabStripMenuEntry::action(
            TabStripText::new("Target group"),
            TabStripText::new("Move tab to target group"),
            TabStripMenuOperation::MoveToGroup(TabStripGroupTarget::from_opaque_bytes(
                b"destination-group",
            )),
        )),
    )
    .entry(TabStripMenuEntry::action(
        TabStripText::new("Remove from group"),
        TabStripText::new("Remove tab from group"),
        TabStripMenuOperation::RemoveFromGroup,
    ))
    .entry(TabStripMenuEntry::action(
        TabStripText::new("Invalid tab entry"),
        TabStripText::new("Must not route"),
        TabStripMenuOperation::Ungroup,
    ))
}

pub(super) fn overlay_projection() -> TabStripProjection {
    let tab_menu = tab_menu_fixture();
    let group_popup = group_popup_fixture();

    TabStripProjection::new(
        PROJECTION_REVISION,
        TabStripCorrelation::from_opaque_bytes(b"correlation"),
    )
    .capabilities(TabStripSurfaceCapabilities::new().restore_available(true))
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"tab"),
            TabStripText::new("tab"),
        )
        .capabilities(
            TabStripTabCapabilities::new()
                .closeable(true)
                .groupable(true),
        )
        .context_menu(tab_menu),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"group"),
            TabStripText::new("group"),
        )
        .capabilities(
            TabStripGroupCapabilities::new()
                .ungroupable(true)
                .closeable(true)
                .recolorable(true),
        )
        .popup(group_popup)
        .swatch(TabStripSwatchDescriptor::new(
            TabStripSwatchTarget::from_opaque_bytes(b"palette-swatch"),
            PALETTE_COLOR,
        )),
    )
}

pub(super) fn assert_tab_menu_routes(routes: &TabStripRouteTable) {
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-0"),
        Some((_, TabStripProposalOperation::RequestClose(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-1"),
        Some((_, TabStripProposalOperation::CloseOthers(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-2"),
        Some((_, TabStripProposalOperation::CloseAll))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-3"),
        Some((_, TabStripProposalOperation::CloseToLeft(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-4"),
        Some((_, TabStripProposalOperation::CloseToRight(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-5"),
        Some((_, TabStripProposalOperation::RestoreClosed))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-6"),
        Some((_, TabStripProposalOperation::SetPinned { pinned: true, .. }))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-7"),
        Some((_, TabStripProposalOperation::CreateGroup(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-8-0"),
        Some((_, TabStripProposalOperation::MoveTabToGroup { .. }))
    ));
    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-9"),
        Some((_, TabStripProposalOperation::RemoveFromGroup(_)))
    ));
    assert!(routes.proposal_for("root-tab-0-menu-10").is_none());
}

pub(super) fn assert_group_popup_routes(routes: &TabStripRouteTable) {
    assert!(matches!(
        routes.proposal_for("root-group-0-popup-0"),
        Some((_, TabStripProposalOperation::Ungroup(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-group-0-popup-1"),
        Some((_, TabStripProposalOperation::CloseGroup(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-group-0-popup-2"),
        Some((_, TabStripProposalOperation::RecolorGroup { .. }))
    ));
    assert!(routes.proposal_for("root-group-0-popup-3").is_none());
    assert!(matches!(
        routes.proposal_for("root-group-0-popup-swatch-0"),
        Some((_, TabStripProposalOperation::RecolorGroup { .. }))
    ));
}
