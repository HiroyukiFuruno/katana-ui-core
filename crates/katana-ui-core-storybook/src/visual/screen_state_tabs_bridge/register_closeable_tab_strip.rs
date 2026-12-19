use super::{
    CloseableTabId, CloseableTabStripAction, StorybookScreenState, TabsScreenAction,
    core_event_name, tabs_update,
};

impl StorybookScreenState {
    pub(in crate::visual) fn register_closeable_tab_strip_select(&mut self, tab_id: &str) {
        self.action_count += 1;
        let events = self
            .tabs
            .apply_core_tab_action(CloseableTabStripAction::SelectTab {
                tab_id: CloseableTabId::new(tab_id),
            });
        let state = if events.is_empty() {
            "tabs.active=missing"
        } else {
            "tabs.active=component"
        };
        let update = tabs_update(
            "select_tab",
            core_event_name(&events, "closeable_tab_select_missing"),
            "active_tab_id",
            "component",
            state,
        );
        self.apply_tabs_update(update);
    }
}

pub(super) fn tabs_action_for_setting(setting: &str) -> Option<TabsScreenAction> {
    match setting {
        "tabs.add" => Some(TabsScreenAction::AddTab),
        "tabs.close" => Some(TabsScreenAction::CloseActive),
        "tabs.pin" => Some(TabsScreenAction::TogglePinActive),
        "tabs.move" => Some(TabsScreenAction::MoveActiveRight),
        "tabs.group" => Some(TabsScreenAction::GroupActive),
        "tabs.overflow" | "tabs.active_scroll" => Some(TabsScreenAction::ToggleOverflow),
        _ => None,
    }
}
