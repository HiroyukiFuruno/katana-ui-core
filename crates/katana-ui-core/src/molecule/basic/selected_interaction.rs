use super::{
    EventRoute, FormField, Menu, MoleculeEventRouting, PlacementConsumer, PlacementEngine,
    PlacementRequest, PlacementResult, UiInteractionState, UiNodeId, UiStateId,
};

pub(super) fn selected_interaction(selected_index: Option<usize>) -> UiInteractionState {
    UiInteractionState {
        has_selection: selected_index.is_some(),
        selected_index: selected_index.unwrap_or_default(),
        ..UiInteractionState::default()
    }
}

impl Menu {
    #[must_use]
    pub fn resolve_panel_placement(&self, request: &PlacementRequest) -> PlacementResult {
        PlacementEngine::resolve_for(PlacementConsumer::Menu, request)
    }
}

impl FormField {
    #[must_use]
    pub fn stable_state_id(mut self, value: impl Into<UiStateId>) -> Self {
        self.state_id = value.into();
        self
    }

    #[must_use]
    pub fn invalid(mut self, value: bool) -> Self {
        self.invalid = value;
        self
    }

    #[must_use]
    pub fn required(mut self, value: bool) -> Self {
        self.required = value;
        self
    }

    #[must_use]
    pub fn control_state_id(mut self, value: impl Into<UiStateId>) -> Self {
        self.control_state_id = Some(value.into());
        self
    }

    #[must_use]
    pub fn helper_text(mut self, value: impl Into<String>) -> Self {
        self.helper_text = value.into();
        self
    }

    #[must_use]
    pub fn invalid_model(&self) -> bool {
        self.invalid
    }

    #[must_use]
    pub fn required_model(&self) -> bool {
        self.required
    }

    #[must_use]
    pub fn control_state_id_model(&self) -> Option<&UiStateId> {
        self.control_state_id.as_ref()
    }

    #[must_use]
    pub fn helper_text_model(&self) -> &str {
        &self.helper_text
    }
}

impl MoleculeEventRouting {
    #[must_use]
    pub fn bubble_nested(
        target: UiNodeId,
        molecule: UiNodeId,
        root: UiNodeId,
        disabled: bool,
    ) -> EventRoute {
        EventRoute::bubble(target, vec![molecule, root], disabled)
    }
}
