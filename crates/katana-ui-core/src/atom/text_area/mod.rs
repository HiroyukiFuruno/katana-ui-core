mod actions;
mod actions_types;
mod autogrow;
mod builders;
mod caret;
mod component_action;
mod editing;
#[cfg(test)]
mod editing_tests;
mod events;
mod options;
#[cfg(feature = "egui")]
mod presentation;
mod state;
#[cfg(test)]
mod synchronization_identity_tests;

use crate::render_model::{UiCommonProps, UiNode, UiNodeKind, UiStateId, UiVisualRole};
use serde::{Deserialize, Serialize};

pub use actions::TextAreaActionOutcome;
pub use actions_types::{
    TextAreaAction, TextAreaCaretMove, TextAreaKey, TextAreaKeyChord, TextAreaResizeDelta,
};
pub use events::{
    TextAreaCompositionPhase, TextAreaCompositionState, TextAreaEvent, TextAreaResizeEvent,
};
pub use options::{
    TextAreaNewlineKey, TextAreaOptions, TextAreaSubmitKey, TextAreaTabBehavior,
    TextAreaValidationError, TextAreaWrapPolicy,
};
pub use state::{TextAreaSelection, TextAreaState};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextArea {
    label: String,
    common: UiCommonProps,
    visual_role: UiVisualRole,
    options: TextAreaOptions,
    state: TextAreaState,
    events: Vec<TextAreaEvent>,
    discard_stale_ime_commit: bool,
    #[serde(default)]
    unverified_ime_range: bool,
}

impl TextArea {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        let options = TextAreaOptions::default();
        Self {
            label: label.into(),
            common: UiCommonProps::default(),
            visual_role: UiVisualRole::Input,
            state: TextAreaState::from_options(&options),
            options,
            events: Vec::new(),
            discard_stale_ime_commit: false,
            unverified_ime_range: false,
        }
    }

    #[must_use]
    pub fn state_id(&self) -> &UiStateId {
        &self.state.state_id
    }

    #[must_use]
    pub fn options(&self) -> &TextAreaOptions {
        &self.options
    }

    #[must_use]
    pub fn state(&self) -> &TextAreaState {
        &self.state
    }

    #[must_use]
    pub fn events(&self) -> &[TextAreaEvent] {
        &self.events
    }

    pub(super) fn set_value(&mut self, value: String) {
        self.options.value = value.clone();
        self.unverified_ime_range = false;
        self.state.set_value(value);
        self.remeasure();
    }

    pub(super) fn remeasure(&mut self) {
        self.state.measure(
            self.options.min_rows,
            self.options.max_rows,
            self.options.auto_grow,
        );
    }
}

impl From<TextArea> for UiNode {
    fn from(value: TextArea) -> Self {
        let interaction = value.state.interaction_state();
        let state_id = value.state.state_id.clone();
        let text_entry = value.options.text_entry_props();
        let text_area = value.options.text_area_props(
            value.state.measured_rows,
            value.state.internal_scroll,
            value.state.resize_width_delta,
            value.state.resize_height_delta,
        );

        UiNode::from_state(UiNodeKind::TextArea, value.label, state_id)
            .common(value.common)
            .disabled(value.options.disabled)
            .focusable(true)
            .interaction(interaction)
            .font_role(value.options.font_role.clone())
            .visual_role(value.visual_role)
            .readonly(value.options.readonly)
            .invalid(value.options.invalid)
            .placeholder(value.options.placeholder.clone())
            .text_entry(text_entry)
            .text_area(text_area)
    }
}
