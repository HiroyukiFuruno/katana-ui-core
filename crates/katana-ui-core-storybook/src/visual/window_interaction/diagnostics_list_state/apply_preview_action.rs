#[cfg(test)]
use super::super::diagnostics_list_option_state::DiagnosticsListOptionState;
use super::{
    DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsListAction, DiagnosticsListEvent,
    DiagnosticsListScreenState, DiagnosticsListStoryAction, DiagnosticsListUpdate,
    DiagnosticsSortBy, assert_preview_event, error_id,
};

impl DiagnosticsListScreenState {
    pub(in crate::visual) fn apply_action(
        &mut self,
        action: DiagnosticsListStoryAction,
    ) -> DiagnosticsListUpdate {
        match action {
            DiagnosticsListStoryAction::ToggleFixPreview => self.toggle_fix_preview(),
            DiagnosticsListStoryAction::OpenBulkPreview => self.open_bulk_preview(),
            DiagnosticsListStoryAction::SelectItem => self.select_item(),
            DiagnosticsListStoryAction::FocusList => self.focus_list(),
            DiagnosticsListStoryAction::HoverItem => self.hover_item(),
            DiagnosticsListStoryAction::KeyboardNavigate => self.keyboard_navigate(),
            DiagnosticsListStoryAction::ScrollRetention => self.scroll_retention(),
        }
    }

    pub(in crate::visual) fn apply_option(&mut self, setting: &str) {
        self.option_state.apply(setting);
        match setting {
            "diagnostics.group_by" => self.apply_filter_action(
                DiagnosticsListAction::SetGroupBy(DiagnosticsGroupBy::Source),
                "diagnostic_group_by_source",
            ),
            "diagnostics.sort_by" => self.apply_filter_action(
                DiagnosticsListAction::SetSortBy(DiagnosticsSortBy::Location),
                "diagnostic_sort_by_location",
            ),
            "diagnostics.severity_filter" => self.apply_severity_filter(),
            "diagnostics.wrap_error_navigation" => {
                self.callback_action = "diagnostic_wrap_navigation_disabled";
            }
            "diagnostics.virtualization" => {
                self.callback_action = "diagnostic_virtualization_windowed";
            }
            "diagnostics.bulk_action" => {
                let _ = self.apply_bulk_fix();
            }
            "diagnostics.fix_preview" => {
                let _ = self.collapse_fix_preview();
            }
            _ => {}
        }
    }

    pub(in crate::visual) const fn callback_action(&self) -> &'static str {
        self.callback_action
    }

    #[cfg(test)]
    pub(in crate::visual) const fn option_state(&self) -> DiagnosticsListOptionState {
        self.option_state
    }

    #[cfg(test)]
    pub(in crate::visual) const fn has_bulk_preview_open(&self) -> bool {
        self.bulk_preview_open
    }

    pub(super) fn toggle_fix_preview(&mut self) -> DiagnosticsListUpdate {
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::ToggleFixPreview(error_id()));
        assert_preview_event(&events, true);
        self.fix_preview_expanded = true;
        self.callback_action = "diagnostic_fix_preview";
        DiagnosticsListUpdate::new(
            "diagnostic_fix_preview",
            "diagnostic_fix_preview_toggled",
            "preview=true",
            "diagnostics.fix_preview",
        )
    }

    pub(super) fn collapse_fix_preview(&mut self) -> DiagnosticsListUpdate {
        if !self.fix_preview_expanded {
            let events = self
                .diagnostics
                .apply_action(DiagnosticsListAction::ToggleFixPreview(error_id()));
            assert_preview_event(&events, true);
        }
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::ToggleFixPreview(error_id()));
        assert_preview_event(&events, false);
        self.fix_preview_expanded = false;
        self.callback_action = "diagnostic_fix_preview";
        DiagnosticsListUpdate::new(
            "diagnostic_fix_preview",
            "diagnostic_fix_preview_toggled",
            "diagnostics.fix_preview=Collapsed",
            "diagnostics.fix_preview",
        )
    }

    pub(super) fn open_bulk_preview(&mut self) -> DiagnosticsListUpdate {
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::OpenBulkPreview);
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::BulkFixPreviewOpened]),
            "core diagnostics list must open bulk preview"
        );
        self.bulk_preview_open = true;
        self.callback_action = "diagnostic_bulk_preview";
        DiagnosticsListUpdate::new(
            "diagnostic_bulk_preview",
            "diagnostic_bulk_preview_opened",
            "diagnostics.bulk_preview=open",
            "diagnostics.bulk_action",
        )
    }

    pub(super) fn hover_item(&mut self) -> DiagnosticsListUpdate {
        self.hovered = true;
        self.callback_action = "diagnostic_hover_item";
        DiagnosticsListUpdate::new(
            "diagnostic_hover_item",
            "hover_start",
            "hover=syntax-error",
            "diagnostics.hover",
        )
    }

    pub(super) fn apply_bulk_fix(&mut self) -> DiagnosticsListUpdate {
        let events = self
            .diagnostics
            .apply_action(DiagnosticsListAction::ConfirmBulkApply);
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::BulkFixApplied { .. }]),
            "core diagnostics list must apply visible quick fixes"
        );
        self.bulk_applied = true;
        self.callback_action = "diagnostic_bulk_apply";
        DiagnosticsListUpdate::new(
            "diagnostic_bulk_apply",
            "diagnostic_bulk_fix_applied",
            "diagnostics.bulk_action=Apply",
            "diagnostics.bulk_action",
        )
    }

    pub(super) fn apply_severity_filter(&mut self) {
        self.apply_filter_action(
            DiagnosticsListAction::SetSeverityFilter([DiagnosticSeverity::Error].into()),
            "diagnostic_filter_error",
        );
        self.severity_filter_error_only = true;
    }

    pub(super) fn apply_filter_action(
        &mut self,
        action: DiagnosticsListAction,
        callback: &'static str,
    ) {
        let events = self.diagnostics.apply_action(action);
        assert!(
            matches!(&events[..], [DiagnosticsListEvent::FilterChanged]),
            "core diagnostics list must emit filter change event"
        );
        self.callback_action = callback;
    }
}
