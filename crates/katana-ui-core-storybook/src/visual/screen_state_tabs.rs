use super::screen_state_tabs_core::core_event_name;

use super::screen_state_tabs_types::tabs_update;

pub(super) use super::screen_state_tabs_types::{
    TabsContextMenuCommand, TabsScreenAction, TabsScreenGroup, TabsScreenState, TabsScreenTab,
    TabsScreenUpdate,
};

use katana_ui_core::widget::molecules::{
    CloseableTab, CloseableTabGroupTarget, CloseableTabId, CloseableTabStripAction,
};

const VISIBLE_TAB_COUNT_BEFORE_OVERFLOW: usize = 4;

const TAB_SCROLL_STEP_PX: usize = 64;

#[cfg(test)]
#[path = "screen_state_tabs/tests.rs"]
mod tests;

#[path = "screen_state_tabs/state_label.rs"]
mod state_label;

#[path = "screen_state_tabs/active_tab_add.rs"]
mod active_tab_add;
