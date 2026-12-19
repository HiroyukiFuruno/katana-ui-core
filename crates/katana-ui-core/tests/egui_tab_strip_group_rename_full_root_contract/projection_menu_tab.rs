use super::*;

pub(super) fn tab_menu_projection(
    revision: u64,
    request_inline_rename: bool,
) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"rename-correlation"),
    )
    .tab(
        TabStripTabDescriptor::new(
            TabStripTabTarget::from_opaque_bytes(b"menu-tab"),
            TabStripText::new("Menu tab"),
        )
        .capabilities(TabStripTabCapabilities::new().selectable(true))
        .context_menu(
            TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
                TabStripText::new("Close"),
                TabStripText::new("Close"),
                TabStripMenuOperation::RequestClose,
            )),
        ),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"rename-group"),
            TabStripText::new("Group"),
        )
        .capabilities(TabStripGroupCapabilities::new().renamable(true))
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Group name"))
                .request_inline_rename(request_inline_rename)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}

pub(super) fn group_then_tab_menu_projection(
    revision: u64,
    request_inline_rename: bool,
) -> TabStripProjection {
    let group = TabStripGroupDescriptor::new(
        TabStripGroupTarget::from_opaque_bytes(b"rename-group"),
        TabStripText::new("Group"),
    )
    .capabilities(TabStripGroupCapabilities::new().renamable(true))
    .popup(
        TabStripGroupPopupPresentation::new()
            .rename_placeholder(TabStripText::new("Group name"))
            .request_inline_rename(request_inline_rename)
            .rename_policy(TabStripRenamePolicy::OnChange),
    );
    let tab = TabStripTabDescriptor::new(
        TabStripTabTarget::from_opaque_bytes(b"menu-tab"),
        TabStripText::new("Menu tab"),
    )
    .capabilities(TabStripTabCapabilities::new().selectable(true))
    .context_menu(
        TabStripContextMenuPresentation::new().entry(TabStripMenuEntry::action(
            TabStripText::new("Close"),
            TabStripText::new("Close"),
            TabStripMenuOperation::RequestClose,
        )),
    );
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"rename-correlation"),
    )
    .group(group)
    .tab(tab)
}

pub(super) fn labeled_projection(revision: u64, label: &str) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"rename-correlation"),
    )
    .group(
        TabStripGroupDescriptor::new(
            TabStripGroupTarget::from_opaque_bytes(b"rename-group"),
            TabStripText::new(label),
        )
        .capabilities(TabStripGroupCapabilities::new().renamable(true))
        .popup(
            TabStripGroupPopupPresentation::new()
                .rename_placeholder(TabStripText::new("Group name"))
                .request_inline_rename(true)
                .rename_policy(TabStripRenamePolicy::OnChange),
        ),
    )
}
