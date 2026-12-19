use super::screen_state_tabs_types::{TabsScreenGroup, TabsScreenState, TabsScreenTab};

use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabGroup, CloseableTabId, CloseableTabKeyboardInput, CloseableTabStrip,
    CloseableTabStripAction, CloseableTabStripEvent, CloseableTabTone,
};

const HEX_COLOR_RADIX: u32 = 16;

const FALLBACK_GROUP_COLOR: u32 = 0x4ec9b0;

pub(in crate::visual) fn core_event_name(
    events: &[CloseableTabStripEvent],
    fallback: &'static str,
) -> &'static str {
    events.last().map_or(fallback, CloseableTabStripEvent::name)
}

fn close_request_tab_ids(events: &[CloseableTabStripEvent]) -> Vec<CloseableTabId> {
    events
        .iter()
        .filter_map(|event| match event {
            CloseableTabStripEvent::TabCloseRequested { tab_id } => Some(tab_id.clone()),
            _ => None,
        })
        .collect()
}

fn core_tab(tab: &TabsScreenTab) -> CloseableTab {
    let mut core = CloseableTab::new(tab.id.as_str(), tab.title.as_str())
        .pinned(tab.pinned)
        .dirty(tab.dirty)
        .closeable(tab.closeable)
        .groupable(tab.groupable)
        .tone(tab_tone(tab.tone));
    if tab.icon_visible {
        core = core.icon("svg");
    }
    if let Some(tooltip) = tab.tooltip.as_ref() {
        core = core.tooltip(tooltip.as_str());
    }
    if let Some(label) = tab.accessibility_label.as_ref() {
        core = core.accessibility_label(label.as_str());
    }
    if let Some(group_id) = tab.group_id.as_ref() {
        core = core.group_id(group_id.as_str());
    }
    core
}

fn tab_tone(tone: &str) -> CloseableTabTone {
    match tone {
        "accent" => CloseableTabTone::Accent,
        "warning" => CloseableTabTone::Warning,
        "danger" => CloseableTabTone::Danger,
        "muted" => CloseableTabTone::Muted,
        _ => CloseableTabTone::Default,
    }
}

const fn tone_label(tone: CloseableTabTone) -> &'static str {
    match tone {
        CloseableTabTone::Accent => "accent",
        CloseableTabTone::Warning => "warning",
        CloseableTabTone::Danger => "danger",
        CloseableTabTone::Muted => "muted",
        CloseableTabTone::Default => "default",
    }
}

#[cfg(test)]
#[path = "screen_state_tabs_core/tests.rs"]
mod tests;

#[path = "screen_state_tabs_core/screen_group.rs"]
mod screen_group;

#[cfg(test)]
use screen_group::{color_for_group, screen_tab};
