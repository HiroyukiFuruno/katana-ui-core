use super::{
    SettingsList, SettingsListAction, SettingsListEvent, SettingsListLayoutMetrics, SettingsValue,
    UiNode, UiNodeId, activation, hit_test, host_action, render, state,
};

impl SettingsList {
    #[must_use]
    pub fn focused_field_id(&self) -> Option<&str> {
        self.focused_field_id.as_deref()
    }

    #[must_use]
    pub fn callback_log(&self) -> &[SettingsListEvent] {
        &self.callback_log
    }

    pub fn apply_settings_action(&mut self, action: SettingsListAction) -> Vec<SettingsListEvent> {
        state::apply(self, action)
    }

    pub fn apply_field_update(
        &mut self,
        field_id: impl Into<String>,
        value: SettingsValue,
    ) -> Vec<SettingsListEvent> {
        self.apply_settings_action(SettingsListAction::UpdateField {
            field_id: field_id.into(),
            value,
        })
    }

    #[must_use]
    pub fn activation_action_for_field(&self, field_id: &str) -> Option<SettingsListAction> {
        activation::field_action(self, field_id)
    }

    #[must_use]
    pub fn action_from_host_plan(
        &self,
        plan: &crate::render_model::UiHostActionPlan,
    ) -> Option<SettingsListAction> {
        host_action::action_from_host_plan(self, plan)
    }

    #[must_use]
    pub fn content_height(&self) -> u32 {
        hit_test::content_height(self)
    }

    #[must_use]
    pub const fn layout_metrics(&self) -> SettingsListLayoutMetrics {
        SettingsListLayoutMetrics::DEFAULT
    }

    #[must_use]
    pub fn field_node_id(field_id: &str) -> UiNodeId {
        UiNodeId::new(Self::field_interaction_id(field_id))
    }

    #[must_use]
    pub fn control_node_id(field_id: &str) -> UiNodeId {
        UiNodeId::new(Self::control_interaction_id(field_id))
    }

    pub(in super::super) fn field_interaction_id(field_id: &str) -> String {
        format!("settings-field:{field_id}")
    }

    pub(in super::super) fn control_interaction_id(field_id: &str) -> String {
        format!("settings-control:{field_id}")
    }
}

impl From<SettingsList> for UiNode {
    fn from(value: SettingsList) -> Self {
        render::render(value)
    }
}
