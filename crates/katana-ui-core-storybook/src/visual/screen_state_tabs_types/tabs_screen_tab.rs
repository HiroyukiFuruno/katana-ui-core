use super::{
    CloseableTab, CloseableTabGroup, CloseableTabTone, DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS,
    DEFAULT_OVERFLOW_TRIGGER_WIDTH, DOCS_GROUP_COLOR, TabsScreenGroup, TabsScreenState,
    TabsScreenTab, TabsScreenUpdate,
};

impl Default for TabsScreenState {
    fn default() -> Self {
        Self {
            tabs: vec![
                TabsScreenTab::new("readme.md", "readme").pinned(true),
                TabsScreenTab::new("editor.rs", "editor").group_id("docs"),
                TabsScreenTab::new("preview.rs", "preview").group_id("docs"),
                TabsScreenTab::new("scratch.md", "scratch").dirty(true),
                TabsScreenTab::new("terminal", "terminal"),
            ],
            groups: vec![TabsScreenGroup::docs()],
            active_tab_id: "scratch.md".to_string(),
            focused_tab_id: None,
            overflow_open: false,
            scroll_x: 0,
            overflow_trigger_width: DEFAULT_OVERFLOW_TRIGGER_WIDTH,
            collapsed_group_auto_expand_ms: DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS,
            context_menu: None,
            recently_closed_tabs: Vec::new(),
        }
    }
}

impl TabsScreenTab {
    pub(in crate::visual) fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon_visible: false,
            pinned: false,
            dirty: false,
            closeable: true,
            groupable: true,
            tone: "default",
            tooltip: None,
            group_id: None,
            accessibility_label: None,
        }
    }

    pub(in crate::visual) fn pinned(mut self, value: bool) -> Self {
        self.pinned = value;
        self
    }

    pub(in crate::visual) fn dirty(mut self, value: bool) -> Self {
        self.dirty = value;
        self
    }

    pub(in crate::visual) fn group_id(mut self, value: impl Into<String>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    pub(in crate::visual) fn to_core_tab(&self) -> CloseableTab {
        let mut tab = CloseableTab::new(self.id.as_str(), self.title.as_str())
            .pinned(self.pinned)
            .dirty(self.dirty)
            .closeable(self.closeable)
            .groupable(self.groupable)
            .tone(tab_tone(self.tone));
        if self.icon_visible {
            tab = tab.icon("svg");
        }
        if let Some(tooltip) = self.tooltip.as_ref() {
            tab = tab.tooltip(tooltip.as_str());
        }
        if let Some(label) = self.accessibility_label.as_ref() {
            tab = tab.accessibility_label(label.as_str());
        }
        if let Some(group_id) = self.group_id.as_ref() {
            tab = tab.group_id(group_id.as_str());
        }
        tab
    }
}

pub(super) fn tab_tone(tone: &str) -> CloseableTabTone {
    match tone {
        "accent" => CloseableTabTone::Accent,
        "warning" => CloseableTabTone::Warning,
        "danger" => CloseableTabTone::Danger,
        "muted" => CloseableTabTone::Muted,
        _ => CloseableTabTone::Default,
    }
}

impl TabsScreenGroup {
    pub(in crate::visual) fn docs() -> Self {
        Self {
            id: "docs".to_string(),
            title: "Docs".to_string(),
            color: DOCS_GROUP_COLOR,
            collapsed: false,
        }
    }

    pub(in crate::visual) fn to_core_group(&self) -> CloseableTabGroup {
        CloseableTabGroup::new(self.id.as_str(), self.title.as_str())
            .color(format!("#{:06x}", self.color))
            .collapsed(self.collapsed)
    }
}

pub(in super::super) const fn tabs_update(
    action: &'static str,
    event: &'static str,
    setting: &'static str,
    value: &'static str,
    state: &'static str,
) -> TabsScreenUpdate {
    TabsScreenUpdate {
        action,
        event,
        setting,
        value,
        state,
    }
}
