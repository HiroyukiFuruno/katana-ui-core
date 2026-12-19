use super::{
    TabStripContextMenuPresentation, TabStripGroupDescriptor, TabStripOverlayPanel,
    TabStripProjection, TabStripRootItem,
};

impl TabStripOverlayPanel {
    pub(in super::super) fn row_y(&self, index: usize) -> f32 {
        self.row_positions
            .get(index)
            .copied()
            .unwrap_or(self.bounds.min.y)
    }
}

pub(in super::super) fn tab_menu_for_path<'a>(
    projection: &'a TabStripProjection,
    path: &str,
) -> Option<&'a TabStripContextMenuPresentation> {
    let mut tab_occurrence = 0;
    let mut group_occurrence = 0;
    for item in &projection.root_items {
        match item {
            TabStripRootItem::Tab(index) if path == format!("root-tab-{tab_occurrence}") => {
                return projection
                    .tabs
                    .get(*index)
                    .and_then(|tab| tab.context_menu.as_ref());
            }
            TabStripRootItem::Group(index) => {
                if let Some(group) = projection.groups.get(*index)
                    && let Some(menu) =
                        tab_menu_for_group(group, &format!("root-group-{group_occurrence}"), path)
                {
                    return Some(menu);
                }
            }
            _ => {}
        }
        match item {
            TabStripRootItem::Tab(_) => tab_occurrence += 1,
            TabStripRootItem::Group(_) => group_occurrence += 1,
        }
    }
    if !projection.root_items.is_empty() {
        return None;
    }
    for (index, tab) in projection.tabs.iter().enumerate() {
        if path == format!("root-tab-{index}") {
            return tab.context_menu.as_ref();
        }
    }
    projection
        .groups
        .iter()
        .enumerate()
        .find_map(|(index, group)| tab_menu_for_group(group, &format!("root-group-{index}"), path))
}

pub(in super::super) fn tab_menu_for_group<'a>(
    group: &'a TabStripGroupDescriptor,
    prefix: &str,
    path: &str,
) -> Option<&'a TabStripContextMenuPresentation> {
    for (index, tab) in group.tabs.iter().enumerate() {
        if path == format!("{prefix}-tab-{index}") {
            return tab.context_menu.as_ref();
        }
    }
    group.groups.iter().enumerate().find_map(|(index, child)| {
        tab_menu_for_group(child, &format!("{prefix}-group-{index}"), path)
    })
}

pub(in super::super) fn group_for_path<'a>(
    projection: &'a TabStripProjection,
    path: &str,
) -> Option<&'a TabStripGroupDescriptor> {
    let mut group_occurrence = 0;
    for item in &projection.root_items {
        if let TabStripRootItem::Group(index) = item
            && let Some(group) = projection.groups.get(*index)
            && let Some(found) =
                group_for_group(group, &format!("root-group-{group_occurrence}"), path)
        {
            return Some(found);
        }
        if matches!(item, TabStripRootItem::Group(_)) {
            group_occurrence += 1;
        }
    }
    if !projection.root_items.is_empty() {
        return None;
    }
    projection
        .groups
        .iter()
        .enumerate()
        .find_map(|(index, group)| group_for_group(group, &format!("root-group-{index}"), path))
}

pub(in super::super) fn group_path_and_group_for_target<'a>(
    projection: &'a TabStripProjection,
    target: &super::super::super::tab_strip_projection_lease::TabStripGroupTarget,
) -> Option<(String, &'a TabStripGroupDescriptor)> {
    let mut group_occurrence = 0;
    for item in &projection.root_items {
        if let super::super::super::tab_strip_projection_lease::TabStripRootItem::Group(index) =
            item
        {
            let prefix = format!("root-group-{group_occurrence}");
            if let Some(group) = projection.groups.get(*index)
                && let Some(found) = group_path_and_group_for_group(group, target, &prefix)
            {
                return Some(found);
            }
            group_occurrence += 1;
        }
    }
    if projection.root_items.is_empty() {
        for (index, group) in projection.groups.iter().enumerate() {
            if let Some(found) =
                group_path_and_group_for_group(group, target, &format!("root-group-{index}"))
            {
                return Some(found);
            }
        }
    }
    None
}

pub(super) fn group_path_and_group_for_group<'a>(
    group: &'a TabStripGroupDescriptor,
    target: &super::super::super::tab_strip_projection_lease::TabStripGroupTarget,
    prefix: &str,
) -> Option<(String, &'a TabStripGroupDescriptor)> {
    if &group.target == target {
        return Some((prefix.to_owned(), group));
    }
    for (index, child) in group.groups.iter().enumerate() {
        if let Some(found) =
            group_path_and_group_for_group(child, target, &format!("{prefix}-group-{index}"))
        {
            return Some(found);
        }
    }
    None
}

pub(in super::super) fn group_for_group<'a>(
    group: &'a TabStripGroupDescriptor,
    prefix: &str,
    path: &str,
) -> Option<&'a TabStripGroupDescriptor> {
    if prefix == path {
        return Some(group);
    }
    group
        .groups
        .iter()
        .enumerate()
        .find_map(|(index, child)| group_for_group(child, &format!("{prefix}-group-{index}"), path))
}
