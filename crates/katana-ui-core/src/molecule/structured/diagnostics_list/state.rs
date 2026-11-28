use super::bulk::{apply_fix, bulk_apply};
use super::{
    DiagnosticId, DiagnosticItem, DiagnosticKeyboardInput, DiagnosticScopeInput,
    DiagnosticScopeKey, DiagnosticsListAction, DiagnosticsListEvent, DiagnosticsListOptions,
    retained_selection::selected_visible_id,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsListState {
    pub selected_id: Option<DiagnosticId>,
    pub expanded_ids: BTreeSet<DiagnosticId>,
    pub loading: bool,
    pub bulk_preview_open: bool,
    #[serde(default)]
    pub collapsed_group_keys: BTreeSet<String>,
    pub selected_scope_key: Option<DiagnosticScopeKey>,
}

impl DiagnosticsListState {
    pub(super) fn apply_action(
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

    pub(super) fn reconcile_scope_selection(&mut self, scopes: &[DiagnosticScopeInput]) {
        if self
            .selected_scope_key
            .as_ref()
            .is_some_and(|key| scopes.iter().any(|scope| &scope.key == key))
        {
            return;
        }
        self.selected_scope_key = scopes.first().map(|scope| scope.key.clone());
    }

    fn select_scope(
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

    fn select(&mut self, id: DiagnosticId) -> Vec<DiagnosticsListEvent> {
        self.selected_id = Some(id.clone());
        vec![DiagnosticsListEvent::DiagnosticSelected { id }]
    }

    fn toggle_fix_preview(&mut self, id: DiagnosticId) -> Vec<DiagnosticsListEvent> {
        let expanded = if self.expanded_ids.contains(&id) {
            self.expanded_ids.remove(&id);
            false
        } else {
            self.expanded_ids.insert(id.clone());
            true
        };
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, expanded }]
    }

    fn open_bulk_preview(&mut self) -> Vec<DiagnosticsListEvent> {
        self.bulk_preview_open = true;
        vec![DiagnosticsListEvent::BulkFixPreviewOpened]
    }

    fn confirm_bulk_apply(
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

    fn apply_keyboard(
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

    fn select_scope_relative(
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

    fn select_visible(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
        forward: bool,
    ) -> Vec<DiagnosticsListEvent> {
        let ids = self
            .visible_items(items, options)
            .into_iter()
            .map(|it| it.id.clone())
            .collect::<Vec<_>>();
        let Some(id) = next_id(&ids, self.selected_id.as_ref(), forward, options) else {
            return Vec::new();
        };
        self.select(id)
    }

    fn select_error(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
        forward: bool,
    ) -> Vec<DiagnosticsListEvent> {
        let visible = self.visible_items(items, options);
        let errors = visible
            .into_iter()
            .filter(|it| it.severity.is_error())
            .map(|it| it.id.clone())
            .collect::<Vec<_>>();
        let Some(id) = next_id(&errors, self.selected_id.as_ref(), forward, options) else {
            return Vec::new();
        };
        self.select(id)
    }

    fn apply_selected_fix(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options).map_or_else(Vec::new, |id| apply_fix(items, id))
    }

    fn toggle_selected_preview(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options)
            .map_or_else(Vec::new, |id| self.toggle_fix_preview(id))
    }

    fn navigate_selected(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options).map_or_else(Vec::new, |id| {
            vec![DiagnosticsListEvent::NavigateRequested { id }]
        })
    }

    fn collapse_selected_preview(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        let Some(id) = selected_visible_id(self, items, options) else {
            return Vec::new();
        };
        if !self.expanded_ids.remove(&id) {
            return Vec::new();
        }
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id,
            expanded: false,
        }]
    }
}

fn next_id(
    ids: &[DiagnosticId],
    current: Option<&DiagnosticId>,
    forward: bool,
    options: &DiagnosticsListOptions,
) -> Option<DiagnosticId> {
    if ids.is_empty() {
        return None;
    }
    let current_index = current.and_then(|id| ids.iter().position(|it| it == id));
    let next_index = match (current_index, forward) {
        (Some(index), true) if index + 1 < ids.len() => index + 1,
        (Some(_), true) if options.wrap_error_navigation => 0,
        (Some(index), false) if index > 0 => index - 1,
        (Some(_), false) if options.wrap_error_navigation => ids.len() - 1,
        (None, _) => 0,
        _ => return None,
    };
    ids.get(next_index).cloned()
}

impl super::DiagnosticSeverity {
    fn is_error(self) -> bool {
        matches!(self, Self::Error)
    }
}
