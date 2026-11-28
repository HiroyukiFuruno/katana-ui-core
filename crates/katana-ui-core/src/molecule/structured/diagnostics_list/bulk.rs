use super::{BulkFixSkipReason, DiagnosticId, DiagnosticItem, DiagnosticsListEvent};
use std::collections::BTreeSet;

pub(super) fn apply_fix(items: &[DiagnosticItem], id: DiagnosticId) -> Vec<DiagnosticsListEvent> {
    items
        .iter()
        .find(|it| it.id == id && it.quickfix.is_some())
        .map_or_else(Vec::new, |_| {
            vec![DiagnosticsListEvent::DiagnosticFixApplied { id }]
        })
}

pub(super) fn bulk_apply(
    items: &[DiagnosticItem],
    visible_ids: &BTreeSet<DiagnosticId>,
) -> Vec<DiagnosticsListEvent> {
    let mut applied_ids = Vec::new();
    let mut skipped_ids = Vec::new();
    for item in items {
        if !visible_ids.contains(&item.id) {
            skipped_ids.push((item.id.clone(), BulkFixSkipReason::FilteredOut));
        } else if item.quickfix.is_some() {
            applied_ids.push(item.id.clone());
        } else {
            skipped_ids.push((item.id.clone(), BulkFixSkipReason::NoQuickfix));
        }
    }
    vec![DiagnosticsListEvent::BulkFixApplied {
        applied_ids,
        skipped_ids,
    }]
}
