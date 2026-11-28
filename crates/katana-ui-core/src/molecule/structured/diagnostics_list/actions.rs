use super::{
    DiagnosticId, DiagnosticScopeKey, DiagnosticSeverity, DiagnosticsGroupBy, DiagnosticsSortBy,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticsListAction {
    SetGroupBy(DiagnosticsGroupBy),
    SetSortBy(DiagnosticsSortBy),
    SetSeverityFilter(BTreeSet<DiagnosticSeverity>),
    SelectScope(DiagnosticScopeKey),
    Select(DiagnosticId),
    Activate(DiagnosticId),
    SupplementalAction { id: DiagnosticId, action_id: String },
    ToggleGroup(String),
    CollapseVisibleGroups,
    ExpandVisibleGroups,
    ToggleFixPreview(DiagnosticId),
    ApplyFix(DiagnosticId),
    OpenBulkPreview,
    ConfirmBulkApply,
    CancelBulkPreview,
    Keyboard(DiagnosticKeyboardInput),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticKeyboardInput {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Enter,
    Space,
    F8,
    ShiftF8,
    ScopeNext,
    ScopePrevious,
}
