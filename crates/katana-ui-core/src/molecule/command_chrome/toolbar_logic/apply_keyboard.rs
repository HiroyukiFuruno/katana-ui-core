use super::{
    CommandChromeContractViolation, CommandChromeDisplayMode, CommandChromeToolbar,
    CommandChromeToolbarEvent, ToolbarInteractionAction, ToolbarKeyboardNavigator, dropdown_key,
    map_toolbar_event,
};

impl CommandChromeToolbar {
    pub(super) fn apply_keyboard(
        &mut self,
        input: crate::molecule::toolbar::ToolbarKeyboardInput,
    ) -> Vec<CommandChromeToolbarEvent> {
        if self.open_dropdown_model().is_some() {
            return dropdown_key(input).map_or_else(Vec::new, |key| self.apply_dropdown_key(key));
        }
        let valid_actions = self.valid_actions();
        let toolbar_actions = valid_actions
            .iter()
            .map(|action| action.to_toolbar_action())
            .collect::<Vec<_>>();
        let result =
            ToolbarKeyboardNavigator::apply(self.focused_index, valid_actions.len(), input);
        self.focused_index = result.focused_index();
        let mut events = self
            .focused_index
            .and_then(|index| valid_actions.get(index))
            .map(|action| CommandChromeToolbarEvent::FocusChanged {
                action_id: action.id().clone(),
            })
            .into_iter()
            .collect::<Vec<_>>();
        if let Some(action_id) = result
            .activated_index()
            .and_then(|index| valid_actions.get(index))
            .map(|action| action.id().clone())
        {
            events.extend(
                self.state
                    .apply_action(
                        &ToolbarInteractionAction::activate(action_id),
                        &toolbar_actions,
                    )
                    .iter()
                    .filter_map(map_toolbar_event),
            );
        }
        events
    }

    pub(super) fn icon_only_violations(&self) -> Vec<CommandChromeContractViolation> {
        if self.display_mode != CommandChromeDisplayMode::IconOnly {
            return Vec::new();
        }
        self.actions
            .iter()
            .flat_map(|action| {
                let missing_icon = (!action.has_non_empty_icon()).then(|| {
                    CommandChromeContractViolation::MissingIconOnlyIcon {
                        action_id: action.id().clone(),
                    }
                });
                let missing_name = (!action.has_accessible_name()).then(|| {
                    CommandChromeContractViolation::MissingIconOnlyAccessibleName {
                        action_id: action.id().clone(),
                    }
                });
                [missing_icon, missing_name].into_iter().flatten()
            })
            .collect()
    }
}
