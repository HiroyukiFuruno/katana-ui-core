use super::settings_list_operation::SettingsListStoryAction;

use super::settings_list_update::SettingsListUpdate;

use katana_ui_core::molecule::{SettingsKeyboardInput, SettingsListAction, SettingsValue};

#[path = "settings_list_state_types.rs"]
mod state_types;

pub(in crate::visual) use state_types::SettingsListScreenState;

const FONT_FIELD_ID: &str = "app.font-size";

const CHAT_SECTION_ID: &str = "chat";

const UPDATED_FONT_SIZE: i64 = 16;

const DEFAULT_FIELD_COUNT: u8 = 1;

const EXPANDED_FIELD_COUNT: u8 = 5;

const DEFAULT_CONTROL_OPTION_COUNT: u8 = 2;

const EXPANDED_CONTROL_OPTION_COUNT: u8 = 4;

const MAX_SCROLL_OFFSET: usize = 3;

#[cfg(test)]
#[path = "settings_list_state/tests.rs"]
mod tests;

#[path = "settings_list_state/has_field_scroll.rs"]
mod has_field_scroll;

#[path = "settings_list_state/apply_option_action.rs"]
mod apply_option_action;
