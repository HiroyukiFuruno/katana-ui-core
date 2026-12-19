use super::{
    DiagnosticKeyboardInput, DiagnosticsListAction, DiagnosticsListEvent,
    DiagnosticsListScreenState, DiagnosticsListUpdate, error_id,
};

impl DiagnosticsListScreenState {
    pub(in crate::visual) const fn selected_item(&self) -> bool {
        self.selected_item
    }

    pub(in crate::visual) const fn keyboard_navigated(&self) -> bool {
        self.keyboard_navigated
    }

    pub(in crate::visual) const fn scroll_retained(&self) -> bool {
        self.scroll_retained
    }

    #[cfg(test)]
    pub(in crate::visual) const fn has_fix_preview(&self) -> bool {
        self.fix_preview_expanded
    }

    #[cfg(test)]
    pub(in crate::visual) const fn has_bulk_applied(&self) -> bool {
        self.bulk_applied
    }

    #[cfg(test)]
    pub(in crate::visual) const fn has_error_filter(&self) -> bool {
        self.severity_filter_error_only
    }

    pub(super) fn select_item(&mut self) -> DiagnosticsListUpdate {
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::Select(error_id()));
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::DiagnosticSelected { id }] if id == &error_id()),
            "core diagnostics list must select a diagnostic item"
        );
        self.selected_item = true;
        self.callback_action = "diagnostic_select_item";
        DiagnosticsListUpdate::new(
            "diagnostic_select_item",
            "diagnostic_selected",
            "selected=syntax-error",
            "diagnostics.selection",
        )
    }

    pub(super) fn focus_list(&mut self) -> DiagnosticsListUpdate {
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::Keyboard(DiagnosticKeyboardInput::F8));
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::DiagnosticSelected { id }] if id == &error_id()),
            "core diagnostics list focus must be backed by keyboard diagnostic selection"
        );
        self.focused = true;
        self.selected_item = true;
        self.callback_action = "diagnostic_focus_list";
        DiagnosticsListUpdate::new(
            "diagnostic_focus_list",
            "diagnostic_selected",
            "focus=syntax-error",
            "diagnostics.focus",
        )
    }

    pub(super) fn keyboard_navigate(&mut self) -> DiagnosticsListUpdate {
        let _ = self
            .diagnostics
            .apply_action(DiagnosticsListAction::Keyboard(DiagnosticKeyboardInput::F8));
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::Keyboard(
                DiagnosticKeyboardInput::Enter,
            ));
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::NavigateRequested { id }] if id == &error_id()),
            "core diagnostics list keyboard enter must request navigation for selected diagnostic"
        );
        self.keyboard_navigated = true;
        self.selected_item = true;
        self.callback_action = "diagnostic_keyboard_navigate";
        DiagnosticsListUpdate::new(
            "diagnostic_keyboard_navigate",
            "diagnostic_jump_requested",
            "jump=syntax-error",
            "diagnostics.keyboard",
        )
    }

    pub(super) fn scroll_retention(&mut self) -> DiagnosticsListUpdate {
        let _ = self
            .diagnostics
            .apply_action(DiagnosticsListAction::Keyboard(
                DiagnosticKeyboardInput::ArrowDown,
            ));
        self.scroll_retained = true;
        self.callback_action = "diagnostic_scroll_retained";
        DiagnosticsListUpdate::new(
            "diagnostic_scroll_retained",
            "diagnostic_visible_range_kept",
            "scroll=selection-retained",
            "diagnostics.virtualization",
        )
    }
}
