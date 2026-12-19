use super::screen_state::StorybookScreenState;

use super::screen_state_tabs::{TabsContextMenuCommand, TabsScreenAction, TabsScreenUpdate};

use super::screen_state_tabs_core::core_event_name;

use super::screen_state_tabs_types::{TabsScreenTab, tabs_update};

use super::storybook_ui_option_contract::StorybookUiOptionContract;

use katana_ui_core::widget::molecules::{
    CloseableTabId, CloseableTabKeyboardInput, CloseableTabStripAction,
};

#[cfg(test)]
#[path = "screen_state_tabs_bridge/tests.rs"]
mod tests;

#[path = "screen_state_tabs_bridge/register_closeable_tab_strip.rs"]
mod register_closeable_tab_strip;
use register_closeable_tab_strip::tabs_action_for_setting;

#[path = "screen_state_tabs_bridge/register_tabs_contract.rs"]
mod register_tabs_contract;
