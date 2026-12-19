use super::{SanitizedTabGroup, SanitizedTabProjection};

use crate::egui::closeable_tab_strip_adapter::CloseableTabStripAdapter;

use crate::molecule::structured::{
    CloseableTab, CloseableTabClosePresentation, CloseableTabGroup, CloseableTabStrip,
};

#[cfg(test)]
use crate::molecule::structured::CloseableTabStripEvent;

#[path = "sanitized_tab_projection_adapter/route.rs"]
mod route;

pub(crate) use route::SanitizedTabProjectionClosedEvent;

use route::SanitizedTabProjectionRouteTable;

pub(crate) struct SanitizedTabProjectionAdapter {
    strip: CloseableTabStrip,
    routes: SanitizedTabProjectionRouteTable,
}

pub(crate) struct SanitizedTabProjectionFrame {
    widget_rect: egui::Rect,
    tab_rects: Vec<egui::Rect>,
    group_rects: Vec<egui::Rect>,
    closed_events: Vec<SanitizedTabProjectionClosedEvent>,
    #[cfg(test)]
    structural_tab_rects: Vec<(String, egui::Rect)>,
    #[cfg(test)]
    structural_close_rects: Vec<(String, egui::Rect)>,
    #[cfg(test)]
    raw_events: Vec<CloseableTabStripEvent>,
}

pub(crate) struct SanitizedTabProjectionBoundaryFacts<'a> {
    pub(crate) widget_rect: egui::Rect,
    pub(crate) rendered_tab_rects: &'a [egui::Rect],
    pub(crate) rendered_group_rects: &'a [egui::Rect],
    #[cfg(test)]
    pub(crate) tab_rects: &'a [(String, egui::Rect)],
    #[cfg(test)]
    pub(crate) close_rects: &'a [(String, egui::Rect)],
    pub(crate) closed_event_count: usize,
    #[cfg(test)]
    pub(crate) events: &'a [CloseableTabStripEvent],
}

fn append_group(
    group: &SanitizedTabGroup,
    path: &[usize],
    parent_group_id: Option<&str>,
    strip: &mut CloseableTabStrip,
    active_id: &mut Option<String>,
    routes: &mut SanitizedTabProjectionRouteTable,
) {
    let group_id = structural_id("group", path);
    routes.insert_group(group_id.clone(), &group.target);
    let mut value = CloseableTabGroup::new(group_id.as_str(), &group.label);
    if let Some(parent_group_id) = parent_group_id {
        value = value.parent_group(parent_group_id);
    }
    *strip = strip.clone().group(value);

    let mut tabs = group.tabs.iter().enumerate().collect::<Vec<_>>();
    tabs.sort_by_key(|(index, tab)| (tab.order, *index));
    for (index, tab) in tabs {
        let tab_id = structural_id("tab", &[path, &[index]].concat());
        routes.insert_tab(tab_id.clone(), &tab.target);
        let mut value = CloseableTab::new(tab_id.as_str(), &tab.label)
            .dirty(tab.capabilities.dirty)
            .pinned(tab.capabilities.pinned)
            .closeable(tab.capabilities.close)
            .group_id(group_id.as_str());
        if let Some(icon) = &tab.icon {
            value = value.svg_icon(icon.clone());
        }
        if let Some(presentation) = &tab.close_presentation {
            value = value.close_presentation(CloseableTabClosePresentation::new(
                presentation.visible_label.clone(),
                presentation.tooltip.clone(),
                presentation.accessibility_label.clone(),
            ));
        }
        if tab.capabilities.active && active_id.is_none() {
            *active_id = Some(tab_id.clone());
        }
        *strip = strip.clone().tab(value);
    }

    let mut nested = group.groups.iter().enumerate().collect::<Vec<_>>();
    nested.sort_by_key(|(index, child)| (child.order, *index));
    for (index, child) in nested {
        let mut child_path = path.to_vec();
        child_path.push(index);
        append_group(
            child,
            &child_path,
            Some(group_id.as_str()),
            strip,
            active_id,
            routes,
        );
    }
}

#[cfg(test)]
#[path = "sanitized_tab_projection_adapter_tests.rs"]
mod tests;

#[path = "sanitized_tab_projection_adapter/projection_sanitized_tab.rs"]
mod projection_sanitized_tab;
#[cfg(test)]
use projection_sanitized_tab::projection_to_state;
#[cfg(test)]
use projection_sanitized_tab::projection_to_strip;
use projection_sanitized_tab::structural_id;
