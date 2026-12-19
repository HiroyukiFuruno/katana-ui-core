use super::{
    ComponentAction, TextSurface, TextSurfaceAction, TextSurfaceActionOutcome,
    TextSurfaceClipboardOperation, TextSurfaceEvent, TextSurfaceHistoryOperation, UiAction,
};

impl TextSurface {
    #[must_use]
    pub fn apply_action(&mut self, action: TextSurfaceAction) -> TextSurfaceActionOutcome {
        match action {
            TextSurfaceAction::TextArea(action) => self.apply_text_area_action(action),
            TextSurfaceAction::Key(key) => self.apply_text_area_key(key),
            TextSurfaceAction::SetFocus(focused) => self.apply_focus(focused),
            TextSurfaceAction::ClipboardRequest(operation) => self.request_clipboard(operation),
            TextSurfaceAction::HistoryRequest(operation) => self.request_history(operation),
            TextSurfaceAction::ScrollBy { delta_x, delta_y } => self.scroll_by(delta_x, delta_y),
            TextSurfaceAction::RequestContextTarget { selection } => {
                self.request_context_target(selection)
            }
            TextSurfaceAction::CancelComposition => self.cancel_composition(),
            TextSurfaceAction::ActivateGutterRow { logical_row } => {
                self.activate_gutter_row(logical_row)
            }
            TextSurfaceAction::ActivateGutterMarker {
                logical_row,
                marker_id,
            } => self.activate_gutter_marker(logical_row, marker_id),
        }
    }

    pub(in super::super) fn clamp_scroll_offset(&mut self) {
        let Some(bounds) = self.state.scroll_bounds else {
            return;
        };
        self.state.scroll_x = self.state.scroll_x.clamp(0, bounds.max_x);
        self.state.scroll_y = self.state.scroll_y.clamp(0, bounds.max_y);
    }

    pub(super) fn apply_focus(&mut self, focused: bool) -> TextSurfaceActionOutcome {
        let was_focused = self.state.text_area.focused;
        let target = self.props.text_area.state_id().clone();
        let action = if focused {
            UiAction::focus(target)
        } else {
            UiAction::blur(target)
        };
        let result = ComponentAction::apply_action(&mut self.props.text_area, &action);
        self.state.text_area = self.props.text_area.state().clone();
        let same_focus = was_focused == self.state.text_area.focused;
        self.caret_affinity = self.caret_affinity.filter(|_| same_focus);
        TextSurfaceActionOutcome {
            handled: result.handled,
            events: result
                .handled
                .then_some(TextSurfaceEvent::FocusChanged(focused))
                .into_iter()
                .collect(),
            state: self.state.clone(),
        }
    }

    pub(super) fn request_clipboard(
        &self,
        operation: TextSurfaceClipboardOperation,
    ) -> TextSurfaceActionOutcome {
        let state = &self.state.text_area;
        let has_selection = state.selection.start != state.selection.end;
        let handled = match operation {
            TextSurfaceClipboardOperation::Copy => !state.disabled && has_selection,
            TextSurfaceClipboardOperation::Cut => {
                !state.disabled && !state.readonly && has_selection
            }
            TextSurfaceClipboardOperation::Paste => !state.disabled && !state.readonly,
        };
        let events = handled
            .then_some(TextSurfaceEvent::ClipboardRequested {
                operation,
                selection_start: state.selection.start,
                selection_end: state.selection.end,
            })
            .into_iter()
            .collect();
        TextSurfaceActionOutcome {
            handled,
            events,
            state: self.state.clone(),
        }
    }

    pub(super) fn request_history(
        &self,
        operation: TextSurfaceHistoryOperation,
    ) -> TextSurfaceActionOutcome {
        let state = &self.state.text_area;
        let handled = !state.disabled && !state.readonly;
        let events = handled
            .then_some(TextSurfaceEvent::HistoryRequested(operation))
            .into_iter()
            .collect();
        TextSurfaceActionOutcome {
            handled,
            events,
            state: self.state.clone(),
        }
    }

    pub(super) fn activate_gutter_row(&self, logical_row: usize) -> TextSurfaceActionOutcome {
        let handled = !self.state.text_area.disabled
            && self.props.gutter.as_ref().is_some_and(|gutter| {
                gutter.is_controlled_automatic()
                    || gutter.rows.iter().any(|row| row.logical_row == logical_row)
            });
        self.gutter_outcome(
            handled,
            TextSurfaceEvent::GutterRowActivated { logical_row },
        )
    }

    pub(super) fn activate_gutter_marker(
        &self,
        logical_row: usize,
        marker_id: String,
    ) -> TextSurfaceActionOutcome {
        let handled = !self.state.text_area.disabled
            && self.props.gutter.as_ref().is_some_and(|gutter| {
                gutter.is_controlled_automatic()
                    || gutter.rows.iter().any(|row| {
                        row.logical_row == logical_row
                            && row.marker_id.as_deref() == Some(&marker_id)
                    })
            });
        self.gutter_outcome(
            handled,
            TextSurfaceEvent::GutterMarkerActivated {
                logical_row,
                marker_id,
            },
        )
    }
}
