use super::{
    FONT_FIELD_ID, MAX_SCROLL_OFFSET, SettingsKeyboardInput, SettingsListAction,
    SettingsListScreenState, SettingsListUpdate,
};
#[cfg(test)]
use crate::visual::window_interaction::settings_list_state::CHAT_SECTION_ID;

impl SettingsListScreenState {
    #[cfg(test)]
    pub(in crate::visual) fn has_collapsed_chat_section(&self) -> bool {
        self.settings
            .collapsed_section_ids()
            .contains(CHAT_SECTION_ID)
    }

    #[cfg(test)]
    pub(in crate::visual) fn has_dirty_font_size(&self) -> bool {
        self.settings.dirty_field_ids().contains(FONT_FIELD_ID)
    }

    pub(super) fn focus_field(&mut self) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::FocusField {
                field_id: Some(FONT_FIELD_ID.to_string()),
            });
        self.focused = true;
        self.callback_action = "settings_focus_field";
        SettingsListUpdate::new(
            "settings_focus_field",
            "settings_field_focused",
            "focus=app.font-size",
            "settings_list.focus",
        )
    }

    pub(super) fn hover_field(&mut self) -> SettingsListUpdate {
        self.hovered = true;
        self.callback_action = "settings_hover_field";
        SettingsListUpdate::new(
            "settings_hover_field",
            "hover_start",
            "hover=app.font-size",
            "settings_list.hover",
        )
    }

    pub(super) fn keyboard_next(&mut self) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::KeyboardField {
                field_id: FONT_FIELD_ID.to_string(),
                input: SettingsKeyboardInput::Tab,
            });
        self.focused = true;
        self.callback_action = "settings_keyboard_next";
        SettingsListUpdate::new(
            "settings_keyboard_next",
            "settings_field_focused",
            "focus=next",
            "settings_list.keyboard",
        )
    }

    pub(super) fn scroll(&mut self) -> SettingsListUpdate {
        self.scroll_offset = (self.scroll_offset + 1).min(MAX_SCROLL_OFFSET);
        self.callback_action = "settings_scroll";
        SettingsListUpdate::new(
            "settings_scroll",
            "scroll_by",
            self.scroll_label(),
            "settings_list.scroll",
        )
    }

    pub(super) fn scroll_label(&self) -> &'static str {
        match self.scroll_offset {
            1 => "scroll=1",
            2 => "scroll=2",
            _ => "scroll=3",
        }
    }
}
