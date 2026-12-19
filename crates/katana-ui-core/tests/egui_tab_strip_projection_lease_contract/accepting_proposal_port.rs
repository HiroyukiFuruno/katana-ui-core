use super::*;

impl TabStripProposalPort for AcceptingProposalPort {
    fn forward_proposal(
        &mut self,
        _proposal: TabStripProposal,
    ) -> Result<(), TabStripProposalPortError> {
        Ok(())
    }
}

#[test]
fn public_boundary_exercises_every_optional_tab_group_and_navigation_builder() {
    let tab_menu = TabStripContextMenuPresentation::new()
        .entry(TabStripMenuEntry::separator())
        .entry(
            TabStripMenuEntry::submenu(TabStripText::new("Move"), TabStripText::new("Move tab"))
                .child(
                    TabStripMenuEntry::action(
                        TabStripText::new("Close"),
                        TabStripText::new("Close tab"),
                        TabStripMenuOperation::RequestClose,
                    )
                    .enabled(false)
                    .checked(true),
                ),
        );
    assert_eq!(
        format!("{tab_menu:?}"),
        "TabStripContextMenuPresentation(..)"
    );

    let swatch = TabStripSwatchDescriptor::new(
        TabStripSwatchTarget::from_opaque_bytes(b"swatch-secret"),
        RgbaColor::new(1, 2, 3, 255),
    )
    .selected(true)
    .accessibility_label(TabStripText::new("Blue"));
    assert_eq!(format!("{swatch:?}"), "TabStripSwatchDescriptor(..)");

    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"tab-secret"),
        TabStripText::new("Document"),
    )
    .tooltip(TabStripText::new("Document tooltip"))
    .accessibility_label(TabStripText::new("Document tab"))
    .capabilities(
        TabStripTabCapabilities::new()
            .active(true)
            .dirty(true)
            .pinned(true)
            .selectable(true)
            .closeable(true)
            .draggable(true)
            .accepts_tab_drop(true)
            .groupable(true)
            .virtual_tab(true),
    )
    .trailing_control(TabStripControlPresentation::new(
        TabStripText::new("Close"),
        TabStripText::new("Close document"),
    ))
    .context_menu(tab_menu);
    let tab_debug = format!("{tab:?}");
    assert!(tab_debug.contains("TabStripTabDescriptor"));
    assert!(!tab_debug.contains("tab-secret"));

    let popup = TabStripGroupPopupPresentation::default()
        .rename_placeholder(TabStripText::new("Group name"))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Ungroup"),
            TabStripText::new("Ungroup tabs"),
            TabStripMenuOperation::Ungroup,
        ));
    assert_eq!(format!("{popup:?}"), "TabStripGroupPopupPresentation(..)");

    let nested = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"nested-secret"),
        TabStripText::new("Nested"),
    );
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"group-secret"),
        TabStripText::new("Group"),
    )
    .accessibility_label(TabStripText::new("Document group"))
    .capabilities(
        TabStripGroupCapabilities::new()
            .collapsed(true)
            .collapsible(true)
            .menu_available(true)
            .renamable(true)
            .recolorable(true)
            .closeable(true)
            .ungroupable(true)
            .draggable(true)
            .accepts_tab_drop(true),
    )
    .swatch(swatch)
    .tab(tab)
    .group(nested)
    .popup(popup);
    let group_debug = format!("{group:?}");
    assert!(group_debug.contains("TabStripGroupDescriptor"));
    assert!(!group_debug.contains("group-secret"));

    let navigation = TabStripNavigationPresentation::new(
        TabStripControlPresentation::new(
            TabStripText::new("Previous"),
            TabStripText::new("Previous tab"),
        ),
        TabStripControlPresentation::new(TabStripText::new("Next"), TabStripText::new("Next tab")),
    )
    .overflow(TabStripControlPresentation::new(
        TabStripText::new("More"),
        TabStripText::new("More tabs"),
    ));
    assert_eq!(
        format!("{navigation:?}"),
        "TabStripNavigationPresentation(..)"
    );

    let projection = TabStripProjection::new(
        9,
        TabStripCorrelation::from_opaque_bytes(b"correlation-secret"),
    )
    .group(group)
    .capabilities(
        TabStripSurfaceCapabilities::new()
            .previous_available(true)
            .next_available(true)
            .overflow_available(true)
            .restore_available(true)
            .create_group_available(true)
            .tab_drop_at_end_available(true),
    )
    .navigation(navigation)
    .scroll_presentation(TabStripScrollPresentation::new().request_active_reveal(true));
    let lease = TabStripProjectionLease::new(projection).with_proposal_port(AcceptingProposalPort);
    assert_eq!(format!("{lease:?}"), "TabStripProjectionLease(..)");

    for operation in [
        TabStripMenuOperation::CloseAll,
        TabStripMenuOperation::RestoreClosed,
        TabStripMenuOperation::CreateGroup,
    ] {
        assert_eq!(format!("{operation:?}"), "TabStripMenuOperation(..)");
    }
}
