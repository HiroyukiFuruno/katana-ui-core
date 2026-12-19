use super::{
    CloseableTabId, CloseableTabStripAction, TAB_SCROLL_STEP_PX, TabsScreenState, TabsScreenUpdate,
    VISIBLE_TAB_COUNT_BEFORE_OVERFLOW, core_event_name, tabs_update,
};

impl TabsScreenState {
    pub(in crate::visual) fn state_label(&self) -> &'static str {
        if self.context_menu.is_some() {
            return "tabs.context=tab-menu";
        }
        if self.overflow_open {
            return "tabs.overflow=menu";
        }
        if self.active_tab().is_some_and(|tab| tab.pinned) {
            return "tabs.pinned=true";
        }
        if self
            .active_tab()
            .and_then(|tab| tab.group_id.as_ref())
            .is_some()
        {
            return "tabs.group=Docs";
        }
        if self.tabs.iter().any(|tab| tab.id == "notes.md") {
            return "tabs.count=6 active=notes.md";
        }
        if self.is_scratch_after_terminal() {
            return "tabs.order=changed";
        }
        if self.active_tab_id == "theme.rs" {
            return "tabs.active=theme.rs follow";
        }
        "tabs.active=scratch.md count=5"
    }

    pub(super) fn move_active_right(&mut self) -> TabsScreenUpdate {
        let visual_ids = self.core_visual_tab_ids();
        let Some(from) = visual_ids
            .iter()
            .position(|tab_id| tab_id == &self.active_tab_id)
        else {
            return tabs_update(
                "move_tab",
                "closeable_tab_move_missing",
                "tabs.move",
                "none",
                "tabs.tab=missing",
            );
        };
        if from + 1 >= visual_ids.len() {
            return tabs_update(
                "move_tab",
                "closeable_tab_move_blocked",
                "tabs.move",
                "blocked",
                "tabs.move=blocked",
            );
        }
        let events = self.apply_core_tab_action(CloseableTabStripAction::MoveTab {
            tab_id: CloseableTabId::new(self.active_tab_id.clone()),
            to_visual_index: from + 1,
        });
        tabs_update(
            "move_tab",
            core_event_name(&events, "closeable_tab_move_blocked"),
            "tabs.move",
            "right",
            "tabs.order=changed",
        )
    }

    pub(super) fn toggle_overflow(&mut self) -> TabsScreenUpdate {
        self.add_many_for_overflow();
        let next_open = !self.overflow_open;
        let hidden_tab_ids = self
            .tabs
            .iter()
            .skip(VISIBLE_TAB_COUNT_BEFORE_OVERFLOW)
            .map(|tab| CloseableTabId::new(tab.id.clone()))
            .collect();
        let events =
            self.apply_core_tab_action(CloseableTabStripAction::OpenOverflow { hidden_tab_ids });
        self.overflow_open = next_open;
        tabs_update(
            "open_overflow",
            core_event_name(&events, "closeable_tab_overflow_missing"),
            "tabs.overflow",
            "menu",
            "tabs.overflow=menu",
        )
    }

    pub(in crate::visual) fn scroll_horizontal(&mut self, delta_x: f32) -> TabsScreenUpdate {
        self.add_many_for_overflow();
        self.context_menu = None;
        if delta_x > 0.0 {
            self.scroll_x = self.scroll_x.saturating_add(TAB_SCROLL_STEP_PX);
        } else {
            self.scroll_x = self.scroll_x.saturating_sub(TAB_SCROLL_STEP_PX);
        }
        tabs_update(
            "tab_strip_scroll",
            "closeable_tab_overflow_scrolled",
            "tabs.overflow",
            "scroll_x",
            "tabs.overflow=scroll",
        )
    }

    pub(in crate::visual) fn focus_tab(&mut self, tab_id: &str) -> TabsScreenUpdate {
        self.context_menu = None;
        if !self.tabs.iter().any(|tab| tab.id == tab_id) {
            return tabs_update(
                "tab_focus",
                "closeable_tab_focus_missing",
                "tabs.focus",
                "missing",
                "tabs.focus=missing",
            );
        }
        self.focused_tab_id = Some(tab_id.to_string());
        tabs_update(
            "tab_focus",
            "closeable_tab_focused",
            "tabs.focus",
            "tab",
            "tabs.focus=tab",
        )
    }

    pub(super) fn is_scratch_after_terminal(&self) -> bool {
        self.tabs.iter().position(|tab| tab.id == "scratch.md")
            > self.tabs.iter().position(|tab| tab.id == "terminal")
    }
}
