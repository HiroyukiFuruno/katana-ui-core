use super::{UiCommonProps, UiHostActionSpec, UiInteractivePreset};

impl UiCommonProps {
    #[must_use]
    pub fn selectable(mut self, value: bool) -> Self {
        self.selectable = value;
        self
    }

    #[must_use]
    pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
        self.accessibility_label = value.into();
        self
    }

    #[must_use]
    pub fn theme_slot(mut self, value: impl Into<String>) -> Self {
        self.theme_slot = value.into();
        self
    }

    #[must_use]
    pub fn semantic_node_id(mut self, value: impl Into<String>) -> Self {
        self.semantic_node_id = value.into();
        self
    }

    #[must_use]
    pub fn host_action(mut self, value: UiHostActionSpec) -> Self {
        self = UiInteractivePreset::control().apply_to_common_defaults(self);
        self.host_actions.push(value);
        self
    }
}
