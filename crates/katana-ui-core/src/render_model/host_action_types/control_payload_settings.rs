use super::{
    UI_SETTINGS_FIELD_ACTIVATE_ACTION_ID, UI_SETTINGS_SECTION_TOGGLE_ACTION_ID,
    UI_TASK_SET_STATE_ACTION_ID, UI_TASK_STATE_ID_PREFIX, UI_TASK_TOGGLE_ACTION_ID,
    UI_TREE_ROW_ACTION_ID, UiHostActionKind, UiHostActionPayload, UiHostActionSpec,
    UiSettingsFieldControlActionPayload, UiSettingsSectionToggleActionPayload,
    UiSurfaceControlActionPayload, UiTaskControlActionPayload, UiTaskControlStateActionPayload,
    UiTreeRowActionKind, UiTreeRowActionPayload,
};

impl UiHostActionSpec {
    #[must_use]
    pub fn new(
        kind: UiHostActionKind,
        action_id: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            action_id: action_id.into(),
            label: label.into(),
            kind,
            enabled: true,
            payload: String::new(),
            typed_payload: UiHostActionPayload::None,
        }
    }

    #[must_use]
    pub fn command(action_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(UiHostActionKind::Command, action_id, label)
    }

    #[must_use]
    pub fn surface_control(action_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(UiHostActionKind::SurfaceControl, action_id, label)
    }

    #[must_use]
    pub fn surface_control_for(
        action_id: impl Into<String>,
        label: impl Into<String>,
        node_id: impl Into<String>,
    ) -> Self {
        Self::surface_control(action_id, label).typed_payload(UiHostActionPayload::SurfaceControl(
            UiSurfaceControlActionPayload::new(node_id),
        ))
    }

    #[must_use]
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }

    #[must_use]
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = value.into();
        self
    }

    #[must_use]
    pub fn typed_payload(mut self, value: UiHostActionPayload) -> Self {
        self.typed_payload = value;
        self
    }

    #[must_use]
    pub fn task_control(
        label: impl Into<String>,
        node_id: impl Into<String>,
        row_index: usize,
    ) -> Self {
        Self::command(UI_TASK_TOGGLE_ACTION_ID, label).typed_payload(
            UiHostActionPayload::TaskControl(UiTaskControlActionPayload::new(node_id, row_index)),
        )
    }

    #[must_use]
    pub fn task_control_state(
        label: impl Into<String>,
        node_id: impl Into<String>,
        row_index: usize,
        marker: impl Into<String>,
    ) -> Self {
        Self::command(UI_TASK_SET_STATE_ACTION_ID, label).typed_payload(
            UiHostActionPayload::TaskControlState(UiTaskControlStateActionPayload::new(
                node_id, row_index, marker,
            )),
        )
    }

    #[must_use]
    pub fn settings_field_control(label: impl Into<String>, field_id: impl Into<String>) -> Self {
        Self::new(
            UiHostActionKind::Custom,
            UI_SETTINGS_FIELD_ACTIVATE_ACTION_ID,
            label,
        )
        .typed_payload(UiHostActionPayload::SettingsFieldControl(
            UiSettingsFieldControlActionPayload::new(field_id),
        ))
    }

    #[must_use]
    pub fn settings_section_toggle(
        label: impl Into<String>,
        section_id: impl Into<String>,
    ) -> Self {
        Self::new(
            UiHostActionKind::Disclosure,
            UI_SETTINGS_SECTION_TOGGLE_ACTION_ID,
            label,
        )
        .typed_payload(UiHostActionPayload::SettingsSectionToggle(
            UiSettingsSectionToggleActionPayload::new(section_id),
        ))
    }

    #[must_use]
    pub fn tree_row(
        label: impl Into<String>,
        node_id: impl Into<String>,
        action_kind: UiTreeRowActionKind,
    ) -> Self {
        Self::new(UiHostActionKind::Custom, UI_TREE_ROW_ACTION_ID, label).typed_payload(
            UiHostActionPayload::TreeRow(UiTreeRowActionPayload::new(node_id, action_kind)),
        )
    }
}

impl UiSettingsSectionToggleActionPayload {
    #[must_use]
    pub fn new(section_id: impl Into<String>) -> Self {
        Self {
            section_id: section_id.into(),
        }
    }
}

impl UiSettingsFieldControlActionPayload {
    #[must_use]
    pub fn new(field_id: impl Into<String>) -> Self {
        Self {
            field_id: field_id.into(),
        }
    }
}

impl UiTaskControlStateActionPayload {
    #[must_use]
    pub fn new(node_id: impl Into<String>, row_index: usize, marker: impl Into<String>) -> Self {
        let node_id = node_id.into();
        Self {
            state_id: format!("{UI_TASK_STATE_ID_PREFIX}{node_id}:{row_index}"),
            node_id,
            row_index,
            marker: marker.into(),
        }
    }
}
