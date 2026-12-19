use crate::render_model::UiRect;

use serde::Serialize;

use sha2::{Digest, Sha256};

use super::accesskit_projection::AccessKitTextInputNode;

use super::root::KucRootEventBatchContext;

const LEDGER_ID: &str = "kuc.text-command.accesskit-evidence";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccessKitTargetClass {
    TextSurfaceContextTarget,
    GlobalActionMenu,
    GlobalAction,
    TextInput,
    Toolbar,
    FloatingToolbar,
    DropdownTrigger,
    DropdownItem,
    SearchControl,
    ContextMenuItem,
    TabStripControl,
    StatusBarSegment,
    DiagnosticsScope,
    DiagnosticsSeverityFilter,
    DiagnosticsItem,
    DiagnosticsFix,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccessKitEvidence {
    pub(crate) response_id: egui::Id,
    pub(crate) bounds: UiRect,
    pub(crate) label: String,
    pub(crate) disabled: bool,
    pub(crate) target_identity: String,
    pub(crate) target_class: AccessKitTargetClass,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct AccessKitFrameEvidence {
    pub(crate) entries: Vec<AccessKitEvidence>,
    pub(crate) text_input_nodes: Vec<AccessKitTextInputNode>,
}

#[derive(Debug, Clone)]
pub(crate) struct BoundAccessKitEvidence {
    root_identity: String,
    state_revision: u64,
    correlation_fingerprint: String,
    entries: Vec<AccessKitEvidence>,
}

#[derive(Debug, Clone, Default)]
struct Ledger(AccessKitFrameEvidence);

struct AccessKitEvidenceLedger;

type PublishLabeledButtonAccessKit =
    fn(&egui::Ui, egui::Id, &str, bool, UiRect, &str, AccessKitTargetClass);

#[allow(non_upper_case_globals)]
pub(crate) const begin_frame: fn(&egui::Context) = AccessKitEvidenceLedger::begin_frame;

#[allow(non_upper_case_globals)]
pub(crate) const record: fn(&egui::Context, AccessKitEvidence) = AccessKitEvidenceLedger::record;

#[allow(non_upper_case_globals)]
pub(crate) const record_text_input_node: fn(&egui::Context, AccessKitTextInputNode) =
    AccessKitEvidenceLedger::record_text_input_node;

#[allow(non_upper_case_globals)]
pub(crate) const publish_labeled_button_accesskit: PublishLabeledButtonAccessKit =
    AccessKitEvidenceLedger::publish_labeled_button_accesskit;

#[allow(non_upper_case_globals)]
pub(crate) const record_custom: fn(
    &egui::Context,
    egui::Id,
    UiRect,
    &str,
    bool,
    &str,
    AccessKitTargetClass,
) = AccessKitEvidenceLedger::record_custom;

#[allow(non_upper_case_globals)]
pub(crate) const finish_frame: fn(&egui::Context) -> AccessKitFrameEvidence =
    AccessKitEvidenceLedger::finish_frame;

#[allow(non_upper_case_globals)]
pub(crate) const snapshot_hash: fn(&[AccessKitEvidence]) -> Result<String, String> =
    AccessKitEvidenceLedger::snapshot_hash;

#[derive(Serialize)]
struct AccessKitEvidenceSnapshot<'a> {
    response_id: String,
    bounds: AccessKitBoundsSnapshot,
    label: &'a str,
    disabled: bool,
    target_class: &'static str,
}

#[derive(Serialize)]
struct AccessKitBoundsSnapshot {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

fn target_class_name(class: AccessKitTargetClass) -> &'static str {
    match class {
        AccessKitTargetClass::TextSurfaceContextTarget => "text-surface-context-target",
        AccessKitTargetClass::GlobalActionMenu => "global-action-menu",
        AccessKitTargetClass::GlobalAction => "global-action",
        AccessKitTargetClass::TextInput => "text-input",
        AccessKitTargetClass::Toolbar => "toolbar",
        AccessKitTargetClass::FloatingToolbar => "floating-toolbar",
        AccessKitTargetClass::DropdownTrigger => "dropdown-trigger",
        AccessKitTargetClass::DropdownItem => "dropdown-item",
        AccessKitTargetClass::SearchControl => "search-control",
        AccessKitTargetClass::ContextMenuItem => "context-menu-item",
        AccessKitTargetClass::TabStripControl => "tab-strip-control",
        AccessKitTargetClass::StatusBarSegment => "status-bar-segment",
        AccessKitTargetClass::DiagnosticsScope => "diagnostics-scope",
        AccessKitTargetClass::DiagnosticsSeverityFilter => "diagnostics-severity-filter",
        AccessKitTargetClass::DiagnosticsItem => "diagnostics-item",
        AccessKitTargetClass::DiagnosticsFix => "diagnostics-fix",
    }
}

#[cfg(test)]
#[path = "accesskit_evidence_tests.rs"]
mod tests;

#[allow(non_upper_case_globals)]
pub(crate) const bind_frame: fn(
    Vec<AccessKitEvidence>,
    &str,
    &KucRootEventBatchContext,
) -> BoundAccessKitEvidence = BoundAccessKitEvidence::bind_frame;

#[path = "accesskit_evidence/access_kit_evidence.rs"]
mod access_kit_evidence;
#[cfg(test)]
use access_kit_evidence::hash_serialized;
