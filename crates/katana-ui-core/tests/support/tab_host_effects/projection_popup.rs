use super::*;

pub fn projection(
    revision: u64,
    tab_a: TabStripTabTarget,
    tab_b: TabStripTabTarget,
    group: TabStripGroupTarget,
) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"host-effects"),
    )
    .tab(
        TabStripTabDescriptor::new(tab_a, TabStripText::new("同じ名前"))
            .capabilities(
                TabStripTabCapabilities::new()
                    .selectable(true)
                    .closeable(true),
            )
            .trailing_control(TabStripControlPresentation::new(
                TabStripText::new("閉じる"),
                TabStripText::new("閉じる"),
            )),
    )
    .tab(
        TabStripTabDescriptor::new(tab_b, TabStripText::new("同じ名前"))
            .capabilities(
                TabStripTabCapabilities::new()
                    .selectable(true)
                    .closeable(true),
            )
            .trailing_control(TabStripControlPresentation::new(
                TabStripText::new("閉じる"),
                TabStripText::new("閉じる"),
            )),
    )
    .group(
        TabStripGroupDescriptor::new(group, TabStripText::new("グループ")).capabilities(
            TabStripGroupCapabilities::new()
                .collapsible(true)
                .draggable(true),
        ),
    )
}

pub fn projection_with_group_menu(
    revision: u64,
    tab: TabStripTabTarget,
    group: TabStripGroupTarget,
) -> TabStripProjection {
    let menu = TabStripContextMenuPresentation::new()
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Pin"),
            TabStripText::new("Pin"),
            TabStripMenuOperation::SetPinned(true),
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Unpin"),
            TabStripText::new("Unpin"),
            TabStripMenuOperation::SetPinned(false),
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Create group"),
            TabStripText::new("Create group"),
            TabStripMenuOperation::CreateGroup,
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Move to group"),
            TabStripText::new("Move to group"),
            TabStripMenuOperation::MoveToGroup(group.clone()),
        ))
        .entry(TabStripMenuEntry::action(
            TabStripText::new("Remove from group"),
            TabStripText::new("Remove from group"),
            TabStripMenuOperation::RemoveFromGroup,
        ));
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"host-menu"),
    )
    .tab(
        TabStripTabDescriptor::new(tab, TabStripText::new("Menu target"))
            .capabilities(
                TabStripTabCapabilities::new()
                    .selectable(true)
                    .groupable(true)
                    .closeable(true),
            )
            .context_menu(menu),
    )
    .group(
        TabStripGroupDescriptor::new(group, TabStripText::new("Menu group"))
            .capabilities(TabStripGroupCapabilities::new().collapsible(true)),
    )
}

pub fn projection_with_popup(
    revision: u64,
    group: TabStripGroupTarget,
    collapsed: bool,
    request_rename: bool,
) -> TabStripProjection {
    projection_with_popup_named(revision, group, collapsed, request_rename, "グループ")
}

pub fn projection_with_popup_named(
    revision: u64,
    group: TabStripGroupTarget,
    collapsed: bool,
    request_rename: bool,
    name: &str,
) -> TabStripProjection {
    TabStripProjection::new(
        revision,
        TabStripCorrelation::from_opaque_bytes(b"host-popup"),
    )
    .group(
        TabStripGroupDescriptor::new(group, TabStripText::new(name))
            .capabilities(
                TabStripGroupCapabilities::new()
                    .collapsed(collapsed)
                    .collapsible(true)
                    .menu_available(true)
                    .renamable(true)
                    .recolorable(true),
            )
            .swatch(
                TabStripSwatchDescriptor::new(
                    TabStripSwatchTarget::from_opaque_bytes(b"swatch-blue"),
                    katana_ui_core::molecule::RgbaColor::new(40, 120, 220, 255),
                )
                .accessibility_label(TabStripText::new("青")),
            )
            .popup(
                TabStripGroupPopupPresentation::new()
                    .rename_placeholder(TabStripText::new("グループ名"))
                    .request_inline_rename(request_rename),
            ),
    )
}

pub fn projection_with_selectable(
    revision: u64,
    correlation: TabStripCorrelation,
    tab: TabStripTabTarget,
    selectable: bool,
) -> TabStripProjection {
    TabStripProjection::new(revision, correlation).tab(
        TabStripTabDescriptor::new(tab, TabStripText::new("失効対象"))
            .capabilities(TabStripTabCapabilities::new().selectable(selectable)),
    )
}
