use super::{
    DiagnosticId, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticScopeInput,
    DiagnosticScopeKey, DiagnosticsListAction, DiagnosticsListEvent, DiagnosticsListOptions,
    DiagnosticsListState, apply_fix, bulk_apply, selected_visible_id,
};

impl DiagnosticsListState {
    pub(in super::super) fn apply_action(
        &mut self,
        action: DiagnosticsListAction,
        items: &[DiagnosticItem],
        scopes: &[DiagnosticScopeInput],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        self.reconcile_scope_selection(scopes);
        match action {
            DiagnosticsListAction::SetGroupBy(_)
            | DiagnosticsListAction::SetSortBy(_)
            | DiagnosticsListAction::SetSeverityFilter(_) => {
                vec![DiagnosticsListEvent::FilterChanged]
            }
            DiagnosticsListAction::Select(id) => {
                /* WHY: 選択状態は非表示項目も保持し、実操作の可視性はActivateとkeyboardで検査する。 */
                if !items.iter().any(|item| item.id == id) {
                    return Vec::new();
                }
                self.select(id)
            }
            DiagnosticsListAction::Activate(id) => self.activate(id, items, options),
            DiagnosticsListAction::SupplementalAction { id, action_id } => {
                self.supplemental_action(id, action_id, items, options)
            }
            DiagnosticsListAction::ToggleGroup(key) => {
                self.set_group_expansion(items, options, Some(key), None)
            }
            DiagnosticsListAction::CollapseVisibleGroups => {
                self.set_group_expansion(items, options, None, Some(false))
            }
            DiagnosticsListAction::ExpandVisibleGroups => {
                self.set_group_expansion(items, options, None, Some(true))
            }
            DiagnosticsListAction::CancelBulkPreview => {
                if !self.bulk_preview_open {
                    return Vec::new();
                }
                self.bulk_preview_open = false;
                vec![DiagnosticsListEvent::BulkFixPreviewCancelled]
            }
            DiagnosticsListAction::SelectScope(key) => self.select_scope(key, scopes),
            DiagnosticsListAction::ToggleFixPreview(id) => self.toggle_fix_preview(id),
            DiagnosticsListAction::ApplyFix(id) => apply_fix(items, id),
            DiagnosticsListAction::OpenBulkPreview => self.open_bulk_preview(),
            DiagnosticsListAction::ConfirmBulkApply => self.confirm_bulk_apply(items, options),
            DiagnosticsListAction::Keyboard(input) => {
                self.apply_keyboard(input, items, scopes, options)
            }
        }
    }

    pub(in super::super) fn reconcile_scope_selection(&mut self, scopes: &[DiagnosticScopeInput]) {
        if self
            .selected_scope_key
            .as_ref()
            .is_some_and(|key| scopes.iter().any(|scope| &scope.key == key))
        {
            return;
        }
        self.selected_scope_key = scopes.first().map(|scope| scope.key.clone());
    }

    pub(super) fn select_scope(
        &mut self,
        key: DiagnosticScopeKey,
        scopes: &[DiagnosticScopeInput],
    ) -> Vec<DiagnosticsListEvent> {
        if scopes.len() < 2 || !scopes.iter().any(|scope| scope.key == key) {
            return Vec::new();
        }
        if self.selected_scope_key.as_ref() == Some(&key) {
            return Vec::new();
        }
        self.selected_scope_key = Some(key.clone());
        vec![DiagnosticsListEvent::ScopeSelected { scope_key: key }]
    }

    pub(super) fn select(&mut self, id: DiagnosticId) -> Vec<DiagnosticsListEvent> {
        self.selected_id = Some(id.clone());
        vec![DiagnosticsListEvent::DiagnosticSelected { id }]
    }

    pub(super) fn open_bulk_preview(&mut self) -> Vec<DiagnosticsListEvent> {
        self.bulk_preview_open = true;
        vec![DiagnosticsListEvent::BulkFixPreviewOpened]
    }

    pub(super) fn confirm_bulk_apply(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        self.bulk_preview_open = false;
        let visible_ids = self
            .visible_snapshot(items, options)
            .visible_ids
            .into_iter()
            .collect();
        bulk_apply(items, &visible_ids)
    }

    pub(super) fn apply_keyboard(
        &mut self,
        input: DiagnosticKeyboardInput,
        items: &[DiagnosticItem],
        scopes: &[DiagnosticScopeInput],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        match input {
            DiagnosticKeyboardInput::F8 => self.select_error(items, options, true),
            DiagnosticKeyboardInput::ShiftF8 => self.select_error(items, options, false),
            DiagnosticKeyboardInput::Space => self.apply_selected_fix(items, options),
            DiagnosticKeyboardInput::Enter => self.navigate_selected(items, options),
            DiagnosticKeyboardInput::ArrowRight => self.toggle_selected_preview(items, options),
            DiagnosticKeyboardInput::ArrowLeft => self.collapse_selected_preview(items, options),
            DiagnosticKeyboardInput::ArrowUp => self.select_visible(items, options, false),
            DiagnosticKeyboardInput::ArrowDown => self.select_visible(items, options, true),
            DiagnosticKeyboardInput::ScopeNext => self.select_scope_relative(scopes, true),
            DiagnosticKeyboardInput::ScopePrevious => self.select_scope_relative(scopes, false),
        }
    }

    pub(super) fn select_scope_relative(
        &mut self,
        scopes: &[DiagnosticScopeInput],
        forward: bool,
    ) -> Vec<DiagnosticsListEvent> {
        if scopes.len() < 2 {
            return Vec::new();
        }
        let index = self
            .selected_scope_key
            .as_ref()
            .and_then(|key| scopes.iter().position(|scope| &scope.key == key))
            .unwrap_or(0);
        let next = if forward {
            (index + 1) % scopes.len()
        } else if index == 0 {
            scopes.len() - 1
        } else {
            index - 1
        };
        self.select_scope(scopes[next].key.clone(), scopes)
    }

    pub(super) fn apply_selected_fix(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options).map_or_else(Vec::new, |id| apply_fix(items, id))
    }
}
