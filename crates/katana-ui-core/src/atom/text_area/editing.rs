use super::caret;
use super::events::{TextAreaCompositionState, TextAreaResizeEvent};
use super::{
    TextArea, TextAreaAction, TextAreaCaretMove, TextAreaEvent, TextAreaResizeDelta,
    TextAreaSelection,
};
use crate::render_model::UiEmojiTextSegments;

impl TextArea {
    pub(super) fn suppresses(&self, action: &TextAreaAction) -> bool {
        self.state.disabled
            || (self.state.readonly
                && matches!(
                    action,
                    TextAreaAction::Type(_)
                        | TextAreaAction::InsertNewline
                        | TextAreaAction::Clear
                        | TextAreaAction::ImeComposition(_)
                        | TextAreaAction::ImeCommit(_)
                        | TextAreaAction::DeleteBackward
                        | TextAreaAction::DeleteForward
                ))
    }

    pub(super) fn insert_text(&mut self, value: String, events: &mut Vec<TextAreaEvent>) -> bool {
        self.replace_selection_or_insert(&value);
        self.options.value = self.state.value.clone();
        events.push(TextAreaEvent::TextInput(value.clone()));
        if contains_emoji(&value) {
            events.push(TextAreaEvent::EmojiInput {
                grapheme_count: caret::count_graphemes(&value),
            });
        }
        events.push(TextAreaEvent::Change(self.state.value.clone()));
        true
    }

    pub(super) fn submit(&mut self, events: &mut Vec<TextAreaEvent>) -> bool {
        events.push(TextAreaEvent::Submit(self.state.value.clone()));
        true
    }

    pub(super) fn insert_newline(&mut self, events: &mut Vec<TextAreaEvent>) -> bool {
        self.replace_selection_or_insert("\n");
        self.options.value = self.state.value.clone();
        events.push(TextAreaEvent::InsertNewline);
        events.push(TextAreaEvent::Change(self.state.value.clone()));
        true
    }

    pub(super) fn clear_value(&mut self, events: &mut Vec<TextAreaEvent>) -> bool {
        self.state.set_value(String::new());
        self.options.value.clear();
        events.push(TextAreaEvent::Change(String::new()));
        true
    }

    pub(super) fn move_caret(&mut self, value: TextAreaCaretMove) -> bool {
        let caret = match value {
            TextAreaCaretMove::PreviousGrapheme => {
                caret::previous_grapheme_start(&self.state.value, self.state.caret)
            }
            TextAreaCaretMove::NextGrapheme => {
                caret::next_grapheme_end(&self.state.value, self.state.caret)
            }
            TextAreaCaretMove::Start => 0,
            TextAreaCaretMove::End => self.state.value.len(),
            TextAreaCaretMove::To(value) => value,
        };
        self.state.set_caret(caret);
        true
    }

    pub(super) fn select(&mut self, value: TextAreaSelection) -> bool {
        self.state.set_selection(value);
        true
    }

    pub(super) fn compose(
        &mut self,
        value: TextAreaCompositionState,
        events: &mut Vec<TextAreaEvent>,
    ) -> bool {
        if !self.options.ime_enabled {
            return false;
        }
        if self.discard_stale_ime_commit {
            return false;
        }
        self.state.composition = Some(value.clone());
        events.push(TextAreaEvent::ImeComposition(value));
        true
    }

    pub(super) fn commit_ime(&mut self, value: String, events: &mut Vec<TextAreaEvent>) -> bool {
        if !self.options.ime_enabled {
            return false;
        }
        self.state.composition = None;
        self.replace_selection_or_insert(&value);
        self.options.value = self.state.value.clone();
        let grapheme_count = caret::count_graphemes(&value);
        events.push(TextAreaEvent::ImeCommit(value.clone()));
        if contains_emoji(&value) {
            events.push(TextAreaEvent::EmojiInput { grapheme_count });
        }
        events.push(TextAreaEvent::Change(self.state.value.clone()));
        true
    }

    pub(super) fn delete_backward(&mut self, events: &mut Vec<TextAreaEvent>) -> bool {
        let previous_value = self.state.value.clone();
        if self.state.selection.start != self.state.selection.end {
            self.replace_selection_or_insert("");
        } else {
            self.state.caret =
                caret::delete_previous_grapheme(&mut self.state.value, self.state.caret);
            self.state.selection = TextAreaSelection::collapsed(self.state.caret);
        }
        if self.state.value == previous_value {
            return false;
        }
        self.options.value = self.state.value.clone();
        events.push(TextAreaEvent::Change(self.state.value.clone()));
        true
    }

    pub(super) fn delete_forward(&mut self, events: &mut Vec<TextAreaEvent>) -> bool {
        let previous_value = self.state.value.clone();
        if self.state.selection.start != self.state.selection.end {
            self.replace_selection_or_insert("");
        } else {
            let caret = caret::clamp_to_char_boundary(&self.state.value, self.state.caret);
            let end = caret::next_grapheme_end(&self.state.value, caret);
            self.state.value.replace_range(caret..end, "");
            self.state.caret = caret;
            self.state.selection = TextAreaSelection::collapsed(caret);
        }
        if self.state.value == previous_value {
            return false;
        }
        self.options.value = self.state.value.clone();
        events.push(TextAreaEvent::Change(self.state.value.clone()));
        true
    }

    pub(super) fn resize(
        &mut self,
        value: TextAreaResizeDelta,
        events: &mut Vec<TextAreaEvent>,
    ) -> bool {
        if !self.options.resize_enabled
            || (self.state.resize_width_delta == value.width_delta
                && self.state.resize_height_delta == value.height_delta)
        {
            return false;
        }
        self.state.resize_width_delta = value.width_delta;
        self.state.resize_height_delta = value.height_delta;
        events.push(TextAreaEvent::Resize(TextAreaResizeEvent {
            rows: self.state.measured_rows,
            internal_scroll: self.state.internal_scroll,
            width_delta: self.state.resize_width_delta,
            height_delta: self.state.resize_height_delta,
        }));
        true
    }

    fn replace_selection_or_insert(&mut self, value: &str) {
        let (start, end) = self.state.selection.ordered();
        let start = caret::clamp_to_char_boundary(&self.state.value, start);
        let end = caret::clamp_to_char_boundary(&self.state.value, end);
        self.state.value.replace_range(start..end, value);
        self.state.caret = start + value.len();
        self.state.selection = TextAreaSelection::collapsed(self.state.caret);
    }

    pub(super) fn push_resize_event(
        &mut self,
        before_rows: u16,
        before_scroll: bool,
        events: &mut Vec<TextAreaEvent>,
    ) {
        self.remeasure();
        if self.state.measured_rows != before_rows || self.state.internal_scroll != before_scroll {
            events.push(TextAreaEvent::Resize(TextAreaResizeEvent {
                rows: self.state.measured_rows,
                internal_scroll: self.state.internal_scroll,
                width_delta: self.state.resize_width_delta,
                height_delta: self.state.resize_height_delta,
            }));
        }
    }
}

fn contains_emoji(value: &str) -> bool {
    UiEmojiTextSegments::split(value)
        .into_iter()
        .any(|segment| segment.emoji)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_delete_removes_one_grapheme_or_the_selected_range() {
        let mut area = TextArea::new("forward-delete").value("あ⭐️x");
        let _ =
            area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection::collapsed(3)));
        let first = area.apply_text_area_action(TextAreaAction::DeleteForward);
        assert!(first.handled);
        assert_eq!(area.state().value, "あx");
        assert_eq!(area.state().selection, TextAreaSelection::collapsed(3));

        let _ = area.apply_text_area_action(TextAreaAction::Select(TextAreaSelection {
            start: 0,
            end: 3,
        }));
        let selected = area.apply_text_area_action(TextAreaAction::DeleteForward);
        assert!(selected.handled);
        assert_eq!(area.state().value, "x");
        assert_eq!(area.state().selection, TextAreaSelection::collapsed(0));
    }
}
