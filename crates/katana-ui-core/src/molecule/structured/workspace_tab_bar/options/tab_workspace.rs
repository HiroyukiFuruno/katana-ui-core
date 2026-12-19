use super::{
    DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS, DEFAULT_OVERFLOW_TRIGGER_WIDTH, UiIconProps,
    WorkspaceTab, WorkspaceTabBarOptions, WorkspaceTabClosePresentation, WorkspaceTabGroup,
    WorkspaceTabGroupId, WorkspaceTabId, WorkspaceTabTone,
};

impl WorkspaceTabClosePresentation {
    #[must_use]
    pub fn new(
        visible_label: impl Into<String>,
        tooltip: impl Into<String>,
        accessibility_label: impl Into<String>,
    ) -> Self {
        Self {
            visible_label: visible_label.into(),
            tooltip: tooltip.into(),
            accessibility_label: accessibility_label.into(),
        }
    }
}

impl WorkspaceTab {
    #[must_use]
    pub fn new(id: impl Into<WorkspaceTabId>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            dirty: false,
            pinned: false,
            closeable: true,
            groupable: true,
            tone: WorkspaceTabTone::Default,
            tooltip: None,
            group_id: None,
            accessibility_label: None,
            close_presentation: None,
        }
    }

    #[must_use]
    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(UiIconProps::new(value));
        self
    }

    #[must_use]
    pub fn svg_icon(mut self, value: UiIconProps) -> Self {
        self.icon = Some(value);
        self
    }

    #[must_use]
    pub fn dirty(mut self, value: bool) -> Self {
        self.dirty = value;
        self
    }

    #[must_use]
    pub fn pinned(mut self, value: bool) -> Self {
        self.pinned = value;
        self
    }

    #[must_use]
    pub fn closeable(mut self, value: bool) -> Self {
        self.closeable = value;
        self
    }

    #[must_use]
    pub fn groupable(mut self, value: bool) -> Self {
        self.groupable = value;
        self
    }

    #[must_use]
    pub fn tone(mut self, value: WorkspaceTabTone) -> Self {
        self.tone = value;
        self
    }

    #[must_use]
    pub fn tooltip(mut self, value: impl Into<String>) -> Self {
        self.tooltip = Some(value.into());
        self
    }

    #[must_use]
    pub fn group_id(mut self, value: impl Into<WorkspaceTabGroupId>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = Some(value.into());
        self
    }

    #[must_use]
    pub fn close_presentation(mut self, value: WorkspaceTabClosePresentation) -> Self {
        self.close_presentation = Some(Box::new(value));
        self
    }

    #[must_use]
    pub fn accessibility_text(&self) -> String {
        self.accessibility_label.clone().unwrap_or_else(|| {
            let dirty = if self.dirty { " dirty" } else { "" };
            let pinned = if self.pinned { " pinned" } else { "" };
            format!("{}{}{}", self.title, dirty, pinned)
        })
    }
}

impl WorkspaceTabGroup {
    #[must_use]
    pub fn new(id: impl Into<WorkspaceTabGroupId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: String::new(),
            parent_group_id: None,
            collapsed: false,
        }
    }

    #[must_use]
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = value.into();
        self
    }

    #[must_use]
    pub fn parent_group(mut self, parent_group_id: impl Into<WorkspaceTabGroupId>) -> Self {
        self.parent_group_id = Some(parent_group_id.into());
        self
    }

    #[must_use]
    pub fn collapsed(mut self, value: bool) -> Self {
        self.collapsed = value;
        self
    }
}

impl Default for WorkspaceTabBarOptions {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            groups: Vec::new(),
            overflow_trigger_width: DEFAULT_OVERFLOW_TRIGGER_WIDTH,
            collapsed_group_auto_expand_ms: DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS,
        }
    }
}
