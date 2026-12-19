use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabGroup, CloseableTabTone, ContextMenuItem,
};

pub(super) const DOCS_GROUP_COLOR: u32 = 0x4a90d9;

const DEFAULT_OVERFLOW_TRIGGER_WIDTH: u16 = 44;

const DEFAULT_COLLAPSED_GROUP_AUTO_EXPAND_MS: u16 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TabsScreenAction {
    AddTab,
    CloseActive,
    TogglePinActive,
    MoveActiveRight,
    GroupActive,
    ToggleOverflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum TabsContextMenuCommand {
    Close,
    CloseOthers,
    CloseAll,
    CloseToRight,
    CloseToLeft,
    RestoreClosed,
    Pin,
    Unpin,
    NewGroup,
    MoveToGroup,
    MoveToExistingGroup(String),
    GroupRename,
    GroupSetColor,
    GroupCollapse,
    GroupExpand,
    GroupMove,
    GroupUngroup,
    GroupClose,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TabsScreenState {
    pub(super) tabs: Vec<TabsScreenTab>,
    pub(super) groups: Vec<TabsScreenGroup>,
    pub(super) active_tab_id: String,
    pub(super) focused_tab_id: Option<String>,
    pub(super) overflow_open: bool,
    pub(super) scroll_x: usize,
    pub(super) overflow_trigger_width: u16,
    pub(super) collapsed_group_auto_expand_ms: u16,
    pub(super) context_menu: Option<TabsContextMenuState>,
    pub(super) recently_closed_tabs: Vec<TabsScreenTab>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TabsContextMenuState {
    pub(super) tab_id: String,
    pub(super) group_id: Option<String>,
    pub(super) x: usize,
    pub(super) y: usize,
    pub(super) commands: Vec<TabsContextMenuCommand>,
    pub(super) items: Vec<ContextMenuItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TabsScreenTab {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) icon_visible: bool,
    pub(super) pinned: bool,
    pub(super) dirty: bool,
    pub(super) closeable: bool,
    pub(super) groupable: bool,
    pub(super) tone: &'static str,
    pub(super) tooltip: Option<String>,
    pub(super) group_id: Option<String>,
    pub(super) accessibility_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TabsScreenGroup {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) color: u32,
    pub(super) collapsed: bool,
}

pub(super) struct TabsScreenUpdate {
    pub(super) action: &'static str,
    pub(super) event: &'static str,
    pub(super) setting: &'static str,
    pub(super) value: &'static str,
    pub(super) state: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_tab_conversion_preserves_optional_presentation_metadata() {
        let mut tab = TabsScreenTab::new("report", "Report");
        tab.icon_visible = true;
        tab.tooltip = Some("Quarterly report".to_string());
        tab.accessibility_label = Some("Quarterly report tab".to_string());

        let core = tab.to_core_tab();
        assert!(core.icon.is_some());
        assert_eq!(Some("Quarterly report"), core.tooltip.as_deref());
        assert_eq!(
            Some("Quarterly report tab"),
            core.accessibility_label.as_deref()
        );
    }
}

#[path = "screen_state_tabs_types/tabs_screen_tab.rs"]
mod tabs_screen_tab;
pub(super) use tabs_screen_tab::tabs_update;
