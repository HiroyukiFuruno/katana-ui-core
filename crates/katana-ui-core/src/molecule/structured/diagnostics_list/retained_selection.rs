use super::state::DiagnosticsListState;
use super::{DiagnosticId, DiagnosticItem, DiagnosticsListOptions};

pub(super) fn selected_visible_id(
    state: &DiagnosticsListState,
    items: &[DiagnosticItem],
    options: &DiagnosticsListOptions,
) -> Option<DiagnosticId> {
    let selected_id = state.selected_id.as_ref()?;
    state
        .visible_items(items, options)
        .into_iter()
        .find(|item| &item.id == selected_id)
        .map(|item| item.id.clone())
}
