use super::super::tab_strip_proposal_port::TabStripProposalOperation;
use super::TabStripRouteTable;
use crate::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripCorrelation, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripProjection, TabStripSurfaceCapabilities,
    TabStripSwatchDescriptor, TabStripSwatchTarget, TabStripTabCapabilities, TabStripTabDescriptor,
    TabStripTabTarget, TabStripText,
};

const BASIC_TAB_MENU_ACTION_COUNT: usize = 8;
const PROJECTION_REVISION: u64 = 11;
const PALETTE_COLOR: crate::molecule::RgbaColor =
    crate::molecule::RgbaColor::new(74, 144, 217, 255);

#[test]
fn overlay_menu_routes_keep_parent_targets_opaque_and_reject_wrong_contexts() {
    let routes = TabStripRouteTable::from_projection(&overlay_projection());
    assert_tab_menu_routes(&routes);
    assert_group_popup_routes(&routes);
}
fn tab_menu_fixture() -> TabStripContextMenuPresentation {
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
fn basic_tab_menu_actions()
-> [(&'static str, &'static str, TabStripMenuOperation); BASIC_TAB_MENU_ACTION_COUNT] {
    [
        ("Close", "Close tab", TabStripMenuOperation::RequestClose),
        (
            "Close others",
            "Close other tabs",
            TabStripMenuOperation::CloseOthers,
        ),
        (
            "Close all",
            "Close all tabs",
            TabStripMenuOperation::CloseAll,
        ),
        (
            "Close left",
            "Close tabs to the left",
            TabStripMenuOperation::CloseToLeft,
        ),
        (
            "Close right",
            "Close tabs to the right",
            TabStripMenuOperation::CloseToRight,
        ),
        (
            "Restore",
            "Restore closed tab",
            TabStripMenuOperation::RestoreClosed,
        ),
        ("Pin", "Pin tab", TabStripMenuOperation::SetPinned(true)),
        (
            "Create group",
            "Create group from tab",
            TabStripMenuOperation::CreateGroup,
        ),
    ]
}
fn group_popup_fixture() -> TabStripGroupPopupPresentation {
    let recolor_swatch = TabStripSwatchTarget::from_opaque_bytes(b"recolor-swatch");
    TabStripGroupPopupPresentation::new()
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Ungroup"),
            TabStripText::new("Ungroup tabs"),
            TabStripMenuOperation::Ungroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Close group"),
            TabStripText::new("Close group"),
            TabStripMenuOperation::CloseGroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Green"),
            TabStripText::new("Use green group color"),
            TabStripMenuOperation::Recolor(recolor_swatch),
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Invalid group entry"),
            TabStripText::new("Must not route"),
            TabStripMenuOperation::CloseAll,
        ))
}
fn overlay_projection() -> TabStripProjection {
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
fn assert_tab_menu_routes(routes: &TabStripRouteTable) {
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
fn assert_group_popup_routes(routes: &TabStripRouteTable) {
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
