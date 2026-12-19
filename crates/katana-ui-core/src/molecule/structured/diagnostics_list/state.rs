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

impl super::DiagnosticSeverity {
    fn is_error(self) -> bool {
        matches!(self, Self::Error)
    }
}

#[path = "state/preview_selected_toggle.rs"]
mod preview_selected_toggle;

#[path = "state/apply_scope_select.rs"]
mod apply_scope_select;
