macro_rules! atom_model {
    ($(#[$meta:meta])* $name:ident, $kind:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        pub struct $name {
            label: String,
            state: AtomState,
        }

        impl $name {
            #[must_use]
            pub fn new(label: impl Into<String>) -> Self {
                Self {
                    label: label.into(),
                    state: AtomState::enabled($kind),
                }
            }

            atom_common_methods!();

            #[must_use]
            pub fn selectable(mut self, value: bool) -> Self {
                self.state.common.selectable = value;
                self
            }

            #[must_use]
            pub fn selected(mut self, value: bool) -> Self {
                self.state.interaction.has_selection = value;
                self.state.interaction.selected_index = usize::from(value);
                self.state.checked = value;
                self
            }

            #[must_use]
            pub fn value(mut self, value: impl Into<String>) -> Self {
                self.state.interaction.value = value.into();
                self
            }

            #[must_use]
            pub fn font_role(mut self, value: impl Into<String>) -> Self {
                self.state.font_role = value.into();
                self
            }

            #[must_use]
            pub fn visual_role(mut self, value: UiVisualRole) -> Self {
                self.state.visual_role = value;
                self
            }

            #[must_use]
            pub fn variant(mut self, value: UiVariant) -> Self {
                self.state.variant = value;
                self.state.status.variant = value;
                self
            }

            #[must_use]
            pub fn tone(mut self, value: UiTone) -> Self {
                self.state.tone = value;
                self
            }

            #[must_use]
            pub fn size(mut self, value: UiSize) -> Self {
                self.state.size = value;
                self
            }

            #[must_use]
            pub fn loading(mut self, value: bool) -> Self {
                self.state.loading = value;
                self
            }

            #[must_use]
            pub fn readonly(mut self, value: bool) -> Self {
                self.state.readonly = value;
                self
            }

            #[must_use]
            pub fn invalid(mut self, value: bool) -> Self {
                self.state.invalid = value;
                self
            }

            #[must_use]
            pub fn placeholder(mut self, value: impl Into<String>) -> Self {
                self.state.placeholder = value.into();
                self
            }

            #[must_use]
            pub fn checked(mut self, value: bool) -> Self {
                self.state.checked = value;
                self.state.interaction.has_selection = value;
                self.state.interaction.selected_index = usize::from(value);
                self
            }

            #[must_use]
            pub fn progress(mut self, determinate: bool, percent: u8) -> Self {
                self.state.determinate = determinate;
                self.state.progress_percent = percent;
                self.state.loading_indicator.mode = if determinate {
                    UiProgressMode::Determinate
                } else {
                    UiProgressMode::Indeterminate
                };
                self
            }

            #[must_use]
            pub fn severity(mut self, value: UiTone) -> Self {
                self.state.severity = value;
                self.state.status.severity = value;
                self
            }

            #[must_use]
            pub fn state_id(&self) -> &UiStateId {
                &self.state.state_id
            }

            #[must_use]
            pub fn stable_state_id(mut self, value: impl Into<UiStateId>) -> Self {
                self.state.state_id = value.into();
                self
            }

            #[must_use]
            pub fn state_snapshot(&self) -> UiComponentState {
                self.state.component_state()
            }

            #[must_use]
            pub fn state_handle(&self) -> UiStateHandle<UiComponentState> {
                UiStateHandle::new(self.state_snapshot())
            }

            #[must_use]
            pub fn set_state(mut self, state: UiComponentState) -> Self {
                self.state.sync_component_state(state);
                self
            }

            #[must_use]
            pub fn update_state(mut self, update_state: impl FnOnce(&mut UiComponentState)) -> Self {
                let mut state = self.state_snapshot();
                update_state(&mut state);
                self.state.sync_component_state(state);
                self
            }

            #[must_use]
            pub fn sync_state(mut self, state_handle: &UiStateHandle<UiComponentState>) -> Self {
                self.state.sync_component_state(state_handle.get());
                self
            }
        }

        impl crate::component::ComponentAction for $name {
            fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
                self.state.apply_action_for_kind($kind, action)
            }
        }

        impl crate::component::ComponentStateBinding for $name {
            fn state_snapshot(&self) -> UiComponentState {
                self.state.component_state()
            }

            fn set_state_snapshot(&mut self, state: UiComponentState) {
                self.state.sync_component_state(state);
            }
        }

        impl From<$name> for UiNode {
            fn from(value: $name) -> Self {
                value.state.node($kind, value.label)
            }
        }
    };
}
