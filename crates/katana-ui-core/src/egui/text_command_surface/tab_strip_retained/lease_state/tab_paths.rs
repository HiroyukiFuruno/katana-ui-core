use super::{TabStripProjection, TabStripRootItem, TabStripTabTarget};

pub(super) fn tab_target_for_path(
    projection: &TabStripProjection,
    path: &str,
) -> Option<TabStripTabTarget> {
    let mut tab_occurrence = 0;
    let mut group_occurrence = 0;
    for item in &projection.root_items {
        match item {
            TabStripRootItem::Tab(index) => {
                if path == format!("root-tab-{tab_occurrence}") {
                    return projection.tabs.get(*index).map(|tab| tab.target.clone());
                }
                tab_occurrence += 1;
            }
            TabStripRootItem::Group(index) => {
                if let Some(group) = projection.groups.get(*index)
                    && let Some(target) =
                        tab_target_for_group(group, &format!("root-group-{group_occurrence}"), path)
                {
                    return Some(target);
                }
                group_occurrence += 1;
            }
        }
    }
    if !projection.root_items.is_empty() {
        return None;
    }
    projection
        .tabs
        .iter()
        .enumerate()
        .find_map(|(index, tab)| (path == format!("root-tab-{index}")).then(|| tab.target.clone()))
        .or_else(|| {
            projection
                .groups
                .iter()
                .enumerate()
                .find_map(|(index, group)| {
                    tab_target_for_group(group, &format!("root-group-{index}"), path)
                })
        })
}

fn tab_target_for_group(
    group: &super::super::TabStripGroupDescriptor,
    prefix: &str,
    path: &str,
) -> Option<TabStripTabTarget> {
    group
        .tabs
        .iter()
        .enumerate()
        .find_map(|(index, tab)| {
            (path == format!("{prefix}-tab-{index}")).then(|| tab.target.clone())
        })
        .or_else(|| {
            group.groups.iter().enumerate().find_map(|(index, child)| {
                tab_target_for_group(child, &format!("{prefix}-group-{index}"), path)
            })
        })
}

pub(super) fn tab_path_for_target(
    projection: &TabStripProjection,
    target: &TabStripTabTarget,
) -> Option<String> {
    let mut tab_occurrence = 0;
    let mut group_occurrence = 0;
    for item in &projection.root_items {
        match item {
            TabStripRootItem::Tab(index) => {
                if projection
                    .tabs
                    .get(*index)
                    .is_some_and(|tab| &tab.target == target)
                {
                    return Some(format!("root-tab-{tab_occurrence}"));
                }
                tab_occurrence += 1;
            }
            TabStripRootItem::Group(index) => {
                if let Some(group) = projection.groups.get(*index)
                    && let Some(path) =
                        tab_path_for_group(group, target, &format!("root-group-{group_occurrence}"))
                {
                    return Some(path);
                }
                group_occurrence += 1;
            }
        }
    }
    if !projection.root_items.is_empty() {
        return None;
    }
    projection
        .tabs
        .iter()
        .enumerate()
        .find_map(|(index, tab)| (&tab.target == target).then(|| format!("root-tab-{index}")))
        .or_else(|| {
            projection
                .groups
                .iter()
                .enumerate()
                .find_map(|(index, group)| {
                    tab_path_for_group(group, target, &format!("root-group-{index}"))
                })
        })
}

fn tab_path_for_group(
    group: &super::super::TabStripGroupDescriptor,
    target: &TabStripTabTarget,
    prefix: &str,
) -> Option<String> {
    group
        .tabs
        .iter()
        .enumerate()
        .find_map(|(index, tab)| (&tab.target == target).then(|| format!("{prefix}-tab-{index}")))
        .or_else(|| {
            group.groups.iter().enumerate().find_map(|(index, child)| {
                tab_path_for_group(child, target, &format!("{prefix}-group-{index}"))
            })
        })
}

pub(super) fn tab_draggable_for_target(
    projection: &TabStripProjection,
    target: &TabStripTabTarget,
) -> Option<bool> {
    for item in &projection.root_items {
        match item {
            TabStripRootItem::Tab(index) => {
                if let Some(tab) = projection.tabs.get(*index)
                    && &tab.target == target
                {
                    return Some(tab.capabilities.draggable);
                }
            }
            TabStripRootItem::Group(index) => {
                if let Some(group) = projection.groups.get(*index)
                    && let Some(draggable) = tab_draggable_in_group(group, target)
                {
                    return Some(draggable);
                }
            }
        }
    }
    if !projection.root_items.is_empty() {
        return None;
    }
    projection
        .tabs
        .iter()
        .find(|tab| &tab.target == target)
        .map(|tab| tab.capabilities.draggable)
        .or_else(|| {
            projection
                .groups
                .iter()
                .find_map(|group| tab_draggable_in_group(group, target))
        })
}

fn tab_draggable_in_group(
    group: &super::super::TabStripGroupDescriptor,
    target: &TabStripTabTarget,
) -> Option<bool> {
    if group.capabilities.collapsed {
        return None;
    }
    group
        .tabs
        .iter()
        .find(|tab| &tab.target == target)
        .map(|tab| tab.capabilities.draggable)
        .or_else(|| {
            group
                .groups
                .iter()
                .find_map(|child| tab_draggable_in_group(child, target))
        })
}
