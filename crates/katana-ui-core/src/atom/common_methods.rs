macro_rules! atom_common_methods {
    () => {
        #[must_use]
        pub fn disabled(mut self, value: bool) -> Self {
            self.state.disabled = value;
            self.state.common.disabled = value;
            self
        }

        #[must_use]
        pub fn focusable(mut self, value: bool) -> Self {
            self.state.focusable = value;
            self.state.common.focusable = value;
            self
        }

        #[must_use]
        pub fn accessibility_label(mut self, value: impl Into<String>) -> Self {
            let label = value.into();
            self.state.accessibility_label = label.clone();
            self.state.common.accessibility_label = label;
            self
        }

        #[must_use]
        pub fn theme_slot(mut self, value: impl Into<String>) -> Self {
            self.state.common.theme_slot = value.into();
            self
        }

        #[must_use]
        pub fn common(mut self, value: UiCommonProps) -> Self {
            self.state.disabled = value.disabled;
            self.state.focusable = value.focusable;
            self.state.accessibility_label = value.accessibility_label.clone();
            self.state.common = value;
            self
        }

        #[must_use]
        pub fn visible(mut self, value: bool) -> Self {
            self.state.common.visible = value;
            self
        }

        #[must_use]
        pub fn width(mut self, value: UiDimension) -> Self {
            self.state.common.width = value;
            self
        }

        #[must_use]
        pub fn height(mut self, value: UiDimension) -> Self {
            self.state.common.height = value;
            self
        }

        #[must_use]
        pub fn display(mut self, value: UiDisplay) -> Self {
            self.state.common.display = value;
            self
        }

        #[must_use]
        pub fn position(mut self, value: UiPosition) -> Self {
            self.state.common.position = value;
            self
        }

        #[must_use]
        pub fn tab_index(mut self, value: i16) -> Self {
            self.state.common.tab_index = Some(value);
            self
        }

        #[must_use]
        pub fn z_index(mut self, value: UiZIndex) -> Self {
            self.state.common.z_index = value;
            self
        }

        #[must_use]
        pub fn cursor(mut self, value: UiCursor) -> Self {
            self.state.common.cursor = value;
            self
        }

        #[must_use]
        pub fn pointer_events(mut self, value: UiPointerEvents) -> Self {
            self.state.common.pointer_events = value;
            self
        }

        #[must_use]
        pub fn host_action(mut self, value: UiHostActionSpec) -> Self {
            self.state.common = self.state.common.host_action(value);
            self
        }

        #[must_use]
        pub fn command_action(
            mut self,
            action_id: impl Into<String>,
            label: impl Into<String>,
        ) -> Self {
            self.state.common = self
                .state
                .common
                .host_action(UiHostActionSpec::command(action_id, label));
            self
        }

        #[must_use]
        pub fn surface_control_action(
            mut self,
            action_id: impl Into<String>,
            label: impl Into<String>,
            node_id: impl Into<String>,
        ) -> Self {
            self.state.common =
                self.state
                    .common
                    .host_action(UiHostActionSpec::surface_control_for(
                        action_id, label, node_id,
                    ));
            self
        }

        #[must_use]
        pub fn task_control_action(
            mut self,
            label: impl Into<String>,
            node_id: impl Into<String>,
            row_index: usize,
        ) -> Self {
            self.state.common = self
                .state
                .common
                .host_action(UiHostActionSpec::task_control(label, node_id, row_index));
            self
        }
    };
}
