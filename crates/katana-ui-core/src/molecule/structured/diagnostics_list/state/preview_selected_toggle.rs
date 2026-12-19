use super::{
    DiagnosticId, DiagnosticItem, DiagnosticsListEvent, DiagnosticsListOptions,
    DiagnosticsListState, selected_visible_id,
};

impl DiagnosticsListState {
    pub(super) fn toggle_fix_preview(&mut self, id: DiagnosticId) -> Vec<DiagnosticsListEvent> {
        let expanded = if self.expanded_ids.contains(&id) {
            self.expanded_ids.remove(&id);
            false
        } else {
            self.expanded_ids.insert(id.clone());
            true
        };
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled { id, expanded }]
    }

    pub(super) fn select_visible(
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

    pub(super) fn select_error(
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

    pub(super) fn toggle_selected_preview(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options)
            .map_or_else(Vec::new, |id| self.toggle_fix_preview(id))
    }

    pub(super) fn navigate_selected(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        selected_visible_id(self, items, options).map_or_else(Vec::new, |id| {
            vec![DiagnosticsListEvent::NavigateRequested { id }]
        })
    }

    pub(super) fn collapse_selected_preview(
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

pub(super) fn next_id(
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
