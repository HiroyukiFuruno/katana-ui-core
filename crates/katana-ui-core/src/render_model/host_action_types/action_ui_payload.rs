use super::{
    UI_TASK_STATE_ID_PREFIX, UiHostActionPlan, UiHostActionSpec, UiNodeId,
    UiSurfaceControlActionPayload, UiTaskControlActionPayload, UiTreeRowActionKind,
    UiTreeRowActionPayload,
};

impl UiTreeRowActionPayload {
    #[must_use]
    pub fn new(node_id: impl Into<String>, action_kind: UiTreeRowActionKind) -> Self {
        Self {
            node_id: node_id.into(),
            action_kind,
        }
    }
}

impl UiSurfaceControlActionPayload {
    #[must_use]
    pub fn new(node_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
        }
    }
}

impl UiTaskControlActionPayload {
    #[must_use]
    pub fn new(node_id: impl Into<String>, row_index: usize) -> Self {
        let node_id = node_id.into();
        Self {
            state_id: format!("{UI_TASK_STATE_ID_PREFIX}{node_id}:{row_index}"),
            node_id,
            row_index,
        }
    }
}

impl UiHostActionPlan {
    #[must_use]
    pub fn new(target: UiNodeId, spec: UiHostActionSpec) -> Self {
        Self {
            target,
            action_id: spec.action_id,
            label: spec.label,
            kind: spec.kind,
            enabled: spec.enabled,
            payload: spec.payload,
            typed_payload: spec.typed_payload,
        }
    }
}
