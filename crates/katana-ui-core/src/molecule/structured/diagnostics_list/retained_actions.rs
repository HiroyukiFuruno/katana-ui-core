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

#[cfg(feature = "egui")]
impl super::DiagnosticsList {
    pub(crate) fn header_options(&self) -> (super::DiagnosticsGroupBy, bool) {
        (self.options.group_by, !self.scopes.is_empty())
    }

    pub(crate) fn selected_scope(&self) -> Option<&super::DiagnosticScopeKey> {
        self.state.selected_scope_key.as_ref()
    }

    pub(crate) fn retain_projection_state(&mut self, previous: &Self) {
        if let Some(key) = &previous.state.selected_scope_key
            && self.scopes.iter().any(|scope| scope.key == *key)
        {
            self.state.selected_scope_key = Some(key.clone());
        }
        /* WHY: 一時的に別の範囲に隠れているグループも、一覧から消えるまでは保持する。 */
        if previous.state.collapsed_group_keys.is_empty() {
            return;
        }
        self.state.collapsed_group_keys = self
            .items
            .iter()
            .map(|item| super::planner::item_group_id(item, self.options.group_by))
            .filter(|id| previous.state.collapsed_group_keys.contains(id))
            .collect();
    }
}

#[cfg(all(test, feature = "egui"))]
#[test]
fn diagnostics_retains_groups_even_when_hidden_by_severity() {
    use super::{
        DiagnosticLocation, DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsList,
        DiagnosticsListAction,
    };
    for group_by in [
        DiagnosticsGroupBy::None,
        DiagnosticsGroupBy::Severity,
        DiagnosticsGroupBy::Source,
        DiagnosticsGroupBy::Location,
    ] {
        let build = || {
            DiagnosticsList::new("test")
                .option(DiagnosticsListOptions {
                    group_by,
                    ..Default::default()
                })
                .item(DiagnosticItem::new(
                    "1",
                    DiagnosticSeverity::Error,
                    "first",
                    DiagnosticLocation::new("file", 1, 1),
                ))
        };
        let mut old = build();
        old.apply_action(DiagnosticsListAction::CollapseVisibleGroups);
        assert_eq!(old.state.collapsed_group_keys.len(), 1);
        let mut next = build();
        next.apply_action(DiagnosticsListAction::SetSeverityFilter(BTreeSet::new()));
        next.retain_projection_state(&old);
        assert_eq!(
            next.state.collapsed_group_keys,
            old.state.collapsed_group_keys
        );
    }
}
