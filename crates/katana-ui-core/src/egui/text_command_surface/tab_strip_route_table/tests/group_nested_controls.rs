use super::*;

#[test]
fn routes_visible_controls_without_requiring_renderer_descriptor_access() {
    let projection =
        TabStripProjection::new(9, TabStripCorrelation::from_opaque_bytes(b"correlation"))
            .capabilities(
                TabStripSurfaceCapabilities::new()
                    .previous_available(true)
                    .next_available(true),
            )
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"tab"),
                    TabStripText::new("label"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true)),
            )
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"group"),
                    TabStripText::new("group"),
                )
                .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
            );
    let routes = TabStripRouteTable::from_projection(&projection);

    assert!(matches!(
        routes.proposal_for("root-tab-0-label"),
        Some((_, TabStripProposalOperation::SelectTab(_)))
    ));
    assert!(matches!(
        routes.proposal_for("root-group-0-header"),
        Some((
            _,
            TabStripProposalOperation::SetGroupCollapsed {
                collapsed: true,
                ..
            }
        ))
    ));
    assert!(routes.proposal_for("tab-strip-next").is_none());
    assert!(routes.proposal_for("missing").is_none());
}

#[test]
fn routes_nested_group_controls_and_tabs_recursively() {
    let nested = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"nested-group"),
        TabStripText::new("nested"),
    )
    .capabilities(TabStripGroupCapabilities::new().collapsible(true))
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"nested-tab"),
            TabStripText::new("nested tab"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true)),
    );
    let projection =
        TabStripProjection::new(10, TabStripCorrelation::from_opaque_bytes(b"correlation")).group(
            TabStripGroupDescriptor::new(
                TabStripGroupTarget::from_opaque_bytes(b"parent-group"),
                TabStripText::new("parent"),
            )
            .group(nested),
        );
    let routes = TabStripRouteTable::from_projection(&projection);

    assert!(matches!(
        routes.proposal_for("root-group-0-group-0-header"),
        Some((
            _,
            TabStripProposalOperation::SetGroupCollapsed {
                collapsed: true,
                ..
            }
        ))
    ));
    assert!(matches!(
        routes.proposal_for("root-group-0-group-0-tab-0-label"),
        Some((_, TabStripProposalOperation::SelectTab(_)))
    ));
}

#[test]
fn nested_menu_entries_are_inserted_recursively_for_set_pinned_and_group_popups() {
    let projection =
        TabStripProjection::new(4, TabStripCorrelation::from_opaque_bytes(b"correlation"))
            .tab(
                TabStripTabDescriptor::new(
                    TabStripTabTarget::from_opaque_bytes(b"tab"),
                    TabStripText::new("tab"),
                )
                .capabilities(TabStripTabCapabilities::new().selectable(true))
                .context_menu(
                    TabStripContextMenuPresentation::new().entry(
                        TabStripMenuEntry::submenu(
                            TabStripText::new("pin-state"),
                            TabStripText::new("pin-state"),
                        )
                        .child(TabStripMenuEntry::action(
                            TabStripText::new("Pin state"),
                            TabStripText::new("Pin state"),
                            TabStripMenuOperation::SetPinned(false),
                        )),
                    ),
                ),
            )
            .group(
                TabStripGroupDescriptor::new(
                    TabStripGroupTarget::from_opaque_bytes(b"group"),
                    TabStripText::new("group"),
                )
                .popup(nested_group_popup_fixture())
                .capabilities(
                    TabStripGroupCapabilities::new()
                        .collapsible(true)
                        .ungroupable(true),
                ),
            );
    let routes = TabStripRouteTable::from_projection(&projection);

    assert!(matches!(
        routes.proposal_for("root-tab-0-menu-0-0"),
        Some((
            _,
            TabStripProposalOperation::SetPinned { pinned: false, .. }
        ))
    ));
    assert!(matches!(
        routes.proposal_for("root-group-0-popup-0-0"),
        Some((_, TabStripProposalOperation::Ungroup(_)))
    ));
    assert!(routes.proposal_for("root-group-0-popup-0-0-0").is_none());
}

pub(super) fn nested_group_popup_fixture() -> TabStripGroupPopupPresentation {
    TabStripGroupPopupPresentation::new().entry(
        TabStripMenuEntry::submenu(TabStripText::new("nested"), TabStripText::new("nested")).child(
            TabStripMenuEntry::action(
                TabStripText::new("Ungroup"),
                TabStripText::new("Ungroup"),
                TabStripMenuOperation::Ungroup,
            )
            .child(TabStripMenuEntry::action(
                TabStripText::new("Remove"),
                TabStripText::new("Remove"),
                TabStripMenuOperation::RemoveFromGroup,
            )),
        ),
    )
}
