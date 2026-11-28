use super::{
    DiagnosticId, DiagnosticItem, DiagnosticsListEvent, DiagnosticsListOptions,
    DiagnosticsListPlanner, DiagnosticsListState, DiagnosticsVisibleSnapshot,
};
use std::collections::BTreeSet;

impl DiagnosticsListState {
    pub(super) fn visible_snapshot(
        &self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> DiagnosticsVisibleSnapshot {
        let mut snapshot = DiagnosticsListPlanner::snapshot_for_scope(
            items,
            options,
            self.selected_scope_key.as_ref(),
        );
        let hidden = snapshot
            .groups
            .iter()
            .filter(|group| self.collapsed_group_keys.contains(&group.id))
            .flat_map(|group| group.item_ids.iter())
            .collect::<BTreeSet<_>>();
        snapshot.visible_ids.retain(|id| !hidden.contains(id));
        snapshot
    }

    pub(super) fn visible_items<'a>(
        &self,
        items: &'a [DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<&'a DiagnosticItem> {
        let ids = self.visible_snapshot(items, options).visible_ids;
        ids.iter()
            .filter_map(|id| items.iter().find(|item| &item.id == id))
            .collect()
    }

    pub(super) fn activate(
        &mut self,
        id: DiagnosticId,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        if !self
            .visible_items(items, options)
            .iter()
            .any(|item| item.id == id)
        {
            return Vec::new();
        }
        self.selected_id = Some(id.clone());
        let mut events = vec![DiagnosticsListEvent::DiagnosticSelected { id: id.clone() }];
        if options.navigate_on_activation {
            events.push(DiagnosticsListEvent::NavigateRequested { id });
        }
        events
    }

    pub(super) fn supplemental_action(
        &self,
        id: DiagnosticId,
        action_id: String,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
    ) -> Vec<DiagnosticsListEvent> {
        let valid = self.visible_items(items, options).iter().any(|item| {
            item.id == id
                && item
                    .supplemental_action
                    .as_ref()
                    .is_some_and(|action| action.id == action_id)
        });
        if valid {
            vec![DiagnosticsListEvent::SupplementalActionRequested { id, action_id }]
        } else {
            Vec::new()
        }
    }

    pub(super) fn set_group_expansion(
        &mut self,
        items: &[DiagnosticItem],
        options: &DiagnosticsListOptions,
        key: Option<String>,
        expanded: Option<bool>,
    ) -> Vec<DiagnosticsListEvent> {
        let snapshot = DiagnosticsListPlanner::snapshot_for_scope(
            items,
            options,
            self.selected_scope_key.as_ref(),
        );
        snapshot
            .groups
            .iter()
            .filter(|group| key.as_ref().is_none_or(|key| key == &group.id))
            .filter_map(|group| {
                let was_expanded = !self.collapsed_group_keys.contains(&group.id);
                let next = expanded.unwrap_or(!was_expanded);
                if was_expanded == next {
                    return None;
                }
                if next {
                    self.collapsed_group_keys.remove(&group.id);
                } else {
                    self.collapsed_group_keys.insert(group.id.clone());
                }
                Some(DiagnosticsListEvent::GroupExpansionChanged {
                    key: group.id.clone(),
                    expanded: next,
                })
            })
            .collect()
    }
}
