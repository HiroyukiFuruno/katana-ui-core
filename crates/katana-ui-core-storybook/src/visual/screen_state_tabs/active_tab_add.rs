use super::{
    CloseableTab, CloseableTabGroupTarget, CloseableTabId, CloseableTabStripAction,
    TabsScreenAction, TabsScreenGroup, TabsScreenState, TabsScreenTab, TabsScreenUpdate,
    core_event_name, tabs_update,
};

impl TabsScreenState {
    pub(in crate::visual) fn apply(&mut self, action: TabsScreenAction) -> TabsScreenUpdate {
        self.context_menu = None;
        match action {
            TabsScreenAction::AddTab => self.add_tab(),
            TabsScreenAction::CloseActive => self.close_active(),
            TabsScreenAction::TogglePinActive => self.toggle_pin_active(),
            TabsScreenAction::MoveActiveRight => self.move_active_right(),
            TabsScreenAction::GroupActive => self.group_active(),
            TabsScreenAction::ToggleOverflow => self.toggle_overflow(),
        }
    }

    pub(in crate::visual) fn active_tab(&self) -> Option<&TabsScreenTab> {
        self.tabs.iter().find(|tab| tab.id == self.active_tab_id)
    }

    pub(in crate::visual) fn unpin_tab_by_icon(&mut self, tab_id: &str) -> TabsScreenUpdate {
        let Some(tab) = self.tabs.iter().find(|tab| tab.id == tab_id) else {
            return tabs_update(
                "tab_pin_icon_unpin",
                "closeable_tab_pin_missing",
                "tabs.pin",
                "none",
                "tabs.tab=missing",
            );
        };
        if !tab.pinned {
            return tabs_update(
                "tab_pin_icon_unpin",
                "closeable_tab_pin_missing",
                "tabs.pin",
                "none",
                "tabs.pinned=false",
            );
        }
        let events = self.apply_core_tab_action(CloseableTabStripAction::UnpinTab {
            tab_id: CloseableTabId::new(tab_id),
        });
        tabs_update(
            "tab_pin_icon_unpin",
            core_event_name(&events, "closeable_tab_pin_missing"),
            "tabs.pin",
            "direct-icon",
            "tabs.pinned=false closeable=true",
        )
    }

    pub(super) fn add_tab(&mut self) -> TabsScreenUpdate {
        let events = self.apply_core_tab_action(CloseableTabStripAction::AddTab {
            tab: CloseableTab::new("notes.md", "notes"),
            activate: true,
        });
        tabs_update(
            "add_tab",
            core_event_name(&events, "closeable_tab_add_skipped"),
            "tabs.add",
            "notes.md",
            "tabs.count=6 active=notes.md",
        )
    }

    pub(super) fn close_active(&mut self) -> TabsScreenUpdate {
        if self.active_tab().is_some_and(|tab| tab.pinned) {
            return tabs_update(
                "close_tab",
                "closeable_tab_close_blocked",
                "tabs.close",
                "blocked",
                "tabs.pinned=true close=blocked",
            );
        }
        let events =
            self.apply_core_tab_action_confirming_dirty(CloseableTabStripAction::CloseTab {
                tab_id: CloseableTabId::new(self.active_tab_id.clone()),
            });
        if self.tabs.iter().any(|tab| tab.id == "scratch.md") {
            let _ = self.apply_core_tab_action(CloseableTabStripAction::SelectTab {
                tab_id: CloseableTabId::new("scratch.md"),
            });
        }
        tabs_update(
            "close_tab",
            core_event_name(&events, "closeable_tab_close_missing"),
            "tabs.close",
            "removed",
            "tabs.count=5 active=scratch.md",
        )
    }

    pub(super) fn toggle_pin_active(&mut self) -> TabsScreenUpdate {
        let Some(tab) = self.active_tab() else {
            return tabs_update(
                "pin_tab",
                "closeable_tab_pin_missing",
                "tabs.pin",
                "none",
                "tabs.tab=missing",
            );
        };
        let pinned = !tab.pinned;
        let action = if pinned {
            CloseableTabStripAction::PinTab {
                tab_id: CloseableTabId::new(self.active_tab_id.clone()),
            }
        } else {
            CloseableTabStripAction::UnpinTab {
                tab_id: CloseableTabId::new(self.active_tab_id.clone()),
            }
        };
        let events = self.apply_core_tab_action(action);
        let state = if pinned {
            "tabs.pinned=true left-fixed"
        } else {
            "tabs.pinned=false closeable=true"
        };
        tabs_update(
            "toggle_pin_tab",
            core_event_name(&events, "closeable_tab_pin_missing"),
            "tabs.pin",
            "toggle",
            state,
        )
    }

    pub(super) fn group_active(&mut self) -> TabsScreenUpdate {
        self.ensure_docs_group();
        let events = self.apply_core_tab_action(CloseableTabStripAction::MoveToGroup {
            tab_id: CloseableTabId::new(self.active_tab_id.clone()),
            target: CloseableTabGroupTarget::Existing("docs".into()),
        });
        tabs_update(
            "move_to_group",
            core_event_name(&events, "closeable_tab_group_missing"),
            "tabs.group",
            "Docs",
            "tabs.group=Docs",
        )
    }

    pub(in crate::visual) fn ensure_docs_group(&mut self) {
        if !self.groups.iter().any(|group| group.id == "docs") {
            self.groups.push(TabsScreenGroup::docs());
        }
    }

    pub(in crate::visual) fn add_many_for_overflow(&mut self) {
        for (id, title) in [("lint.md", "lint"), ("theme.rs", "theme")] {
            if !self.tabs.iter().any(|tab| tab.id == id) {
                self.tabs.push(TabsScreenTab::new(id, title));
            }
        }
    }
}
