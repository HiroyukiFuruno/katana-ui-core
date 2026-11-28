use super::props::TextSurfacePresentation;
use super::surface_model::TextSurface;
use crate::render_model::UiStateId;

impl TextSurface {
    /// Synchronizes field placeholder and validity without changing focus, selection or composition.
    #[cfg(feature = "egui")]
    pub(crate) fn synchronize_field_presentation(
        &mut self,
        placeholder: &str,
        invalid: bool,
    ) -> bool {
        if !self
            .props
            .text_area
            .synchronize_field_presentation(placeholder, invalid)
        {
            return false;
        }
        self.state.text_area = self.props.text_area.state().clone();
        true
    }

    /// Synchronizes a controlled identity without replacing KUC-owned interaction state.
    pub fn synchronize_state_id(&mut self, value: impl Into<UiStateId>) -> bool {
        if !self.props.text_area.synchronize_state_id(value) {
            return false;
        }
        self.state.text_area.state_id = self.props.text_area.state_id().clone();
        self.state.text_area.composition = None;
        true
    }

    #[cfg(feature = "egui")]
    pub(crate) fn invalidate_composition_binding(&mut self) {
        self.props.text_area.invalidate_composition_binding();
        self.state.text_area.composition = None;
    }

    #[must_use]
    pub fn has_controlled_automatic_gutter(&self) -> bool {
        self.props
            .gutter
            .as_ref()
            .is_some_and(super::gutter::TextSurfaceGutter::is_controlled_automatic)
    }

    /// Applies host-controlled presentation without fabricating an interaction action/event.
    /// KUC-owned focus, drag, scroll, IME/preedit, layout and texture state stay intact.
    pub fn synchronize_presentation(&mut self, mut value: TextSurfacePresentation) -> bool {
        let selection_changed = self.state.text_area.selection.start != value.selection_start
            || self.state.text_area.selection.end != value.selection_end;
        let value_changed = self
            .props
            .text_area
            .synchronize_value(std::mem::take(&mut value.value));
        if value_changed || selection_changed {
            self.preferred_column = None;
            self.caret_affinity = None;
        }
        let mut changed = value_changed;
        changed |= self
            .props
            .text_area
            .synchronize_selection(crate::atom::TextAreaSelection {
                start: value.selection_start,
                end: value.selection_end,
            });
        changed |= self.props.text_area.synchronize_input_policy(
            value.readonly,
            value.disabled,
            value.ime_enabled,
            value.input_policy.submit_key,
            value.input_policy.newline_key,
            value.input_policy.tab_behavior,
        );
        let presentation_changed =
            self.props.spans != value.spans || self.presentation_properties_changed(&value);
        let request_changed = self.props.scroll_request != value.scroll_request
            || self.props.focus_request != value.focus_request;
        self.apply_presentation_properties(value);
        self.state.text_area = self.props.text_area.state().clone();
        if value_changed {
            self.state.scroll_bounds = None;
        }
        changed || presentation_changed || request_changed
    }

    fn presentation_properties_changed(&self, value: &TextSurfacePresentation) -> bool {
        self.props.annotations != value.annotations
            || self
                .props
                .gutter
                .as_ref()
                .and_then(|gutter| gutter.controlled_automatic.as_ref())
                != value.automatic_gutter.as_ref()
            || self.props.accessibility_label != value.accessibility_label
            || self.props.accessibility_actions != value.accessibility_actions
            || self.props.context_target_label != value.context_target_label
            || self.props.disabled_reason != value.disabled_reason
    }

    fn apply_presentation_properties(&mut self, value: TextSurfacePresentation) {
        self.props.spans = value.spans;
        self.props.annotations = value.annotations;
        self.props.gutter = value
            .automatic_gutter
            .map(super::gutter::TextSurfaceGutter::from_controlled_automatic);
        self.props.accessibility_label = value.accessibility_label;
        self.props.accessibility_actions = value.accessibility_actions;
        self.props.context_target_label = value.context_target_label;
        self.props.disabled_reason = value.disabled_reason;
        self.props.scroll_request = value.scroll_request;
        self.props.focus_request = value.focus_request;
    }
}
