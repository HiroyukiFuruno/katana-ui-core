use super::{TextArea, TextAreaEvent};
use crate::component::ComponentAction;
use crate::interaction::{UiAction, UiActionResult, UiActionSource};

impl TextArea {
    fn sync_focus(&mut self, focused: bool) {
        self.state.focused = focused;
        self.events.push(if focused {
            TextAreaEvent::Focus
        } else {
            TextAreaEvent::Blur
        });
    }

    fn paste_text_action(&mut self, text: &str) {
        self.unverified_ime_range = false;
        self.replace_selection_or_insert(text);
        self.options.value.clone_from(&self.state.value);
        self.remeasure();
    }
}

impl ComponentAction for TextArea {
    fn apply_action(&mut self, action: &UiAction) -> UiActionResult {
        let before = self.state.interaction_state();
        if action.target() != self.state_id() || self.state.disabled {
            return UiActionResult::ignored(self.state_id().clone(), before);
        }

        if !self.apply_text_action(action) {
            return UiActionResult::ignored(self.state_id().clone(), before);
        }
        UiActionResult::handled(
            self.state_id().clone(),
            action,
            before,
            self.state.interaction_state(),
        )
    }
}

impl TextArea {
    fn apply_text_action(&mut self, action: &UiAction) -> bool {
        match action {
            UiAction::SetValue { value, .. } if !self.state.readonly => {
                self.set_value(value.clone());
                true
            }
            UiAction::ClearValue { .. } if !self.state.readonly => {
                self.set_value(String::new());
                true
            }
            UiAction::SetCursorSelection {
                cursor,
                selection_start,
                selection_end,
                ..
            } => {
                self.unverified_ime_range =
                    !self
                        .state
                        .set_grapheme_selection(*cursor, *selection_start, *selection_end);
                true
            }
            UiAction::CopySelection { .. } => true,
            UiAction::PasteText { text, .. } if !self.state.readonly => {
                self.paste_text_action(text);
                true
            }
            UiAction::Press {
                source: UiActionSource::InputSubmit,
                ..
            } => true,
            UiAction::SetFocus { focused, .. } => {
                self.sync_focus(*focused);
                true
            }
            _ => false,
        }
    }
}
