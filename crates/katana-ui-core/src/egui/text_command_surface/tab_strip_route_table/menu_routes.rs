use super::super::tab_strip_projection_lease::{
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripGroupTarget,
    TabStripMenuEntry, TabStripMenuOperation, TabStripTabTarget,
};
use super::{TabStripRoute, TabStripRouteTable};
use std::collections::BTreeMap;

impl TabStripRouteTable {
    pub(super) fn insert_group_popup(
        routes: &mut BTreeMap<String, TabStripRoute>,
        popup: &TabStripGroupPopupPresentation,
        group: &TabStripGroupDescriptor,
        path: String,
    ) {
        for (index, entry) in popup.entries.iter().enumerate() {
            Self::insert_group_popup_entry(routes, entry, &group.target, format!("{path}-{index}"));
        }
        for (index, swatch) in group.swatches.iter().enumerate() {
            routes.insert(
                format!("{path}-swatch-{index}"),
                TabStripRoute::RecolorGroup {
                    group: group.target.copy_for_route(),
                    swatch: swatch.target.copy_for_route(),
                },
            );
        }
    }

    fn insert_group_popup_entry(
        routes: &mut BTreeMap<String, TabStripRoute>,
        entry: &TabStripMenuEntry,
        group: &TabStripGroupTarget,
        path: String,
    ) {
        if let Some(route) = Self::group_popup_route(entry.operation.as_ref(), group) {
            routes.insert(path.clone(), route);
        }
        for (index, child) in entry.children.iter().enumerate() {
            Self::insert_group_popup_entry(routes, child, group, format!("{path}-{index}"));
        }
    }

    pub(super) fn tab_menu_route(
        operation: Option<&TabStripMenuOperation>,
        tab: &TabStripTabTarget,
    ) -> Option<TabStripRoute> {
        match operation? {
            TabStripMenuOperation::RequestClose => {
                Some(TabStripRoute::RequestClose(tab.copy_for_route()))
            }
            TabStripMenuOperation::CloseOthers => {
                Some(TabStripRoute::CloseOthers(tab.copy_for_route()))
            }
            TabStripMenuOperation::CloseAll => Some(TabStripRoute::CloseAll),
            TabStripMenuOperation::CloseToLeft => {
                Some(TabStripRoute::CloseToLeft(tab.copy_for_route()))
            }
            TabStripMenuOperation::CloseToRight => {
                Some(TabStripRoute::CloseToRight(tab.copy_for_route()))
            }
            TabStripMenuOperation::RestoreClosed => Some(TabStripRoute::RestoreClosed),
            TabStripMenuOperation::SetPinned(true) => {
                Some(TabStripRoute::Pin(tab.copy_for_route()))
            }
            TabStripMenuOperation::SetPinned(false) => {
                Some(TabStripRoute::Unpin(tab.copy_for_route()))
            }
            TabStripMenuOperation::CreateGroup => {
                Some(TabStripRoute::CreateGroup(tab.copy_for_route()))
            }
            TabStripMenuOperation::MoveToGroup(group) => Some(TabStripRoute::MoveTabToGroup {
                tab: tab.copy_for_route(),
                group: group.copy_for_route(),
            }),
            TabStripMenuOperation::RemoveFromGroup => {
                Some(TabStripRoute::RemoveFromGroup(tab.copy_for_route()))
            }
            TabStripMenuOperation::Ungroup
            | TabStripMenuOperation::CloseGroup
            | TabStripMenuOperation::Recolor(_) => None,
        }
    }

    fn group_popup_route(
        operation: Option<&TabStripMenuOperation>,
        group: &TabStripGroupTarget,
    ) -> Option<TabStripRoute> {
        match operation? {
            TabStripMenuOperation::Ungroup => Some(TabStripRoute::Ungroup(group.copy_for_route())),
            TabStripMenuOperation::CloseGroup => {
                Some(TabStripRoute::CloseGroup(group.copy_for_route()))
            }
            TabStripMenuOperation::Recolor(swatch) => Some(TabStripRoute::RecolorGroup {
                group: group.copy_for_route(),
                swatch: swatch.copy_for_route(),
            }),
            TabStripMenuOperation::RequestClose
            | TabStripMenuOperation::CloseOthers
            | TabStripMenuOperation::CloseAll
            | TabStripMenuOperation::CloseToLeft
            | TabStripMenuOperation::CloseToRight
            | TabStripMenuOperation::RestoreClosed
            | TabStripMenuOperation::SetPinned(_)
            | TabStripMenuOperation::CreateGroup
            | TabStripMenuOperation::MoveToGroup(_)
            | TabStripMenuOperation::RemoveFromGroup => None,
        }
    }
}
