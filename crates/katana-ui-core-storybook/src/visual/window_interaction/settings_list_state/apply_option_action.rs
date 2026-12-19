#[cfg(test)]
use super::state_types::SettingsListOptionState;
use super::{
    CHAT_SECTION_ID, EXPANDED_CONTROL_OPTION_COUNT, EXPANDED_FIELD_COUNT, FONT_FIELD_ID,
    SettingsListAction, SettingsListScreenState, SettingsListStoryAction, SettingsListUpdate,
    SettingsValue, UPDATED_FONT_SIZE,
};

impl SettingsListScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: SettingsListStoryAction,
    ) -> SettingsListUpdate {
        match action {
            SettingsListStoryAction::UpdateField => self.update_field(
                "settings_filter_update_collapse",
                "settings_field_changed",
                "dirty=font-size",
            ),
            SettingsListStoryAction::SetQuery => self.set_query(),
            SettingsListStoryAction::ToggleSection => self.toggle_section(),
            SettingsListStoryAction::ResetField => self.reset_field(),
            SettingsListStoryAction::FocusField => self.focus_field(),
            SettingsListStoryAction::HoverField => self.hover_field(),
            SettingsListStoryAction::KeyboardNext => self.keyboard_next(),
            SettingsListStoryAction::Scroll => self.scroll(),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        match setting {
            "settings_list.label" => self.option_state.label_workspace = true,
            "settings_list.density" => self.option_state.density_compact = true,
            "settings_list.dirty_visualization" => self.option_state.dirty_highlight = true,
            "settings_list.query" => {
                let _ = self.apply_action(SettingsListStoryAction::SetQuery);
            }
            "settings_list.sections" => self.option_state.sections_app_lint = true,
            "settings_list.section_label" => self.option_state.section_label_editor = true,
            "settings_list.section_description" => {
                self.option_state.section_description_visible = true;
            }
            "settings_list.section_icon" => self.option_state.section_icon_gear = true,
            "settings_list.field_count" => self.option_state.field_count = EXPANDED_FIELD_COUNT,
            "settings_list.section_footer" => self.option_state.section_footer_policy = true,
            "settings_list.default_collapsed" | "settings_list.section_collapsible" => {
                self.apply_section_option(setting);
                let _ = self.apply_action(SettingsListStoryAction::ToggleSection);
            }
            "settings_list.field_label" => self.option_state.field_label_font_size = true,
            "settings_list.field_description" => {
                self.option_state.field_description_visible = true;
            }
            "settings_list.control_kind" => {
                self.option_state.control_kind_number = true;
                self.record_control_update();
            }
            "settings_list.control_options" => {
                self.option_state.control_option_count = EXPANDED_CONTROL_OPTION_COUNT;
                self.record_control_update();
            }
            "settings_list.custom_control" => {
                self.option_state.custom_control_button = true;
                self.record_control_update();
            }
            "settings_list.set_value" => {
                self.option_state.value_changed = true;
                self.record_control_update();
            }
            "settings_list.reset" => {
                self.option_state.reset_default = true;
                let _ = self.apply_action(SettingsListStoryAction::ResetField);
            }
            _ => {}
        }
    }

    pub(in crate::visual) const fn callback_action(&self) -> &'static str {
        self.callback_action
    }

    #[cfg(test)]
    pub(in crate::visual) const fn option_state(&self) -> SettingsListOptionState {
        self.option_state
    }

    #[cfg(test)]
    pub(in crate::visual) const fn has_query_filter(&self) -> bool {
        self.query_filter
    }

    pub(super) fn set_query(&mut self) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::SetQuery(Some("format".to_string())));
        self.query_filter = true;
        self.callback_action = "settings_query_filter";
        SettingsListUpdate::new(
            "settings_query_filter",
            "settings_query_changed",
            "settings_list.query=format",
            "settings_list.query",
        )
    }

    pub(super) fn update_field(
        &mut self,
        action: &'static str,
        event: &'static str,
        state: &'static str,
    ) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::UpdateField {
                field_id: FONT_FIELD_ID.to_string(),
                value: SettingsValue::Number(UPDATED_FONT_SIZE),
            });
        self.callback_action = "settings_update_field";
        SettingsListUpdate::new(action, event, state, "settings_list.set_value")
    }

    pub(super) fn toggle_section(&mut self) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::ToggleSection {
                section_id: CHAT_SECTION_ID.to_string(),
            });
        self.callback_action = "settings_toggle_section";
        SettingsListUpdate::new(
            "settings_toggle_section",
            "settings_list_section_collapsed",
            "settings_list.section.collapsed=true",
            "settings_list.default_collapsed",
        )
    }

    pub(super) fn reset_field(&mut self) -> SettingsListUpdate {
        self.settings
            .apply_settings_action(SettingsListAction::ResetField {
                field_id: FONT_FIELD_ID.to_string(),
            });
        self.callback_action = "settings_reset_field";
        SettingsListUpdate::new(
            "settings_reset_field",
            "settings_field_reset",
            "settings_list.reset=default",
            "settings_list.reset",
        )
    }

    pub(super) fn apply_section_option(&mut self, setting: &str) {
        if setting == "settings_list.section_collapsible" {
            self.option_state.section_collapsible = true;
            return;
        }
        self.option_state.default_collapsed = true;
    }

    pub(super) fn record_control_update(&mut self) {
        let _ = self.update_field(
            "settings_update_field",
            "settings_field_changed",
            "settings_list.value=changed",
        );
    }
}
