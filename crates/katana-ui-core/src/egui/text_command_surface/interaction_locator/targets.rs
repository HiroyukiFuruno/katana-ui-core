use super::types::{KucInteractionActionClass, LocatorTarget};

use super::{
    AccessKitEvidence, AccessKitTargetClass, EguiCommandChromeActionFrame,
    EguiCommandChromeFrameRecord, EguiCommandChromeSearchFrameRecord, EguiContextMenuFrameRecord,
};

pub(super) const TEXT_SURFACE_CONTEXT_TARGET_ID: &str = "kuc.text-surface.context-target";

pub(super) fn append_search_text_input_target(
    targets: &mut Vec<LocatorTarget>,
    record: &EguiCommandChromeSearchFrameRecord,
    evidence: &[AccessKitEvidence],
) {
    if let Some(accesskit) = evidence_for(
        evidence,
        &record.query.hit_target,
        KucInteractionActionClass::TextInput,
        record.query.frame.accessibility.root.disabled,
    ) {
        targets.push(LocatorTarget {
            action_identity: record.query.hit_target.clone(),
            action_class: KucInteractionActionClass::TextInput,
            disabled: record.query.frame.accessibility.root.disabled,
            evidence: accesskit,
        });
    }
}

pub(super) fn append_context_menu_targets(
    targets: &mut Vec<LocatorTarget>,
    record: &EguiContextMenuFrameRecord,
    evidence: &[AccessKitEvidence],
) {
    for item in &record.items {
        if let Some(accesskit) = evidence_for(
            evidence,
            &item.id,
            KucInteractionActionClass::ContextMenuItem,
            item.disabled,
        ) {
            targets.push(LocatorTarget {
                action_identity: item.id.clone(),
                action_class: KucInteractionActionClass::ContextMenuItem,
                disabled: item.disabled,
                evidence: accesskit,
            });
        }
    }
}

pub(super) fn append_generic_targets(
    targets: &mut Vec<LocatorTarget>,
    evidence: &[AccessKitEvidence],
) {
    for action_class in [
        KucInteractionActionClass::GlobalActionMenu,
        KucInteractionActionClass::GlobalAction,
        KucInteractionActionClass::StatusBarSegment,
        KucInteractionActionClass::DiagnosticsScope,
        KucInteractionActionClass::DiagnosticsSeverityFilter,
        KucInteractionActionClass::DiagnosticsItem,
        KucInteractionActionClass::DiagnosticsFix,
    ] {
        let target_class = accesskit_class(action_class);
        for value in evidence
            .iter()
            .filter(|value| value.target_class == target_class)
        {
            targets.push(LocatorTarget {
                action_identity: value.target_identity.clone(),
                action_class,
                disabled: value.disabled,
                evidence: value.clone(),
            });
        }
    }
}

pub(super) fn overlapping_enabled_bounds(
    targets: &[LocatorTarget],
) -> Vec<crate::render_model::UiRect> {
    let mut overlapping = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        if target.disabled || overlapping.contains(&target.evidence.bounds) {
            continue;
        }
        if targets[index + 1..]
            .iter()
            .any(|other| !other.disabled && other.evidence.bounds == target.evidence.bounds)
        {
            overlapping.push(target.evidence.bounds);
        }
    }
    overlapping
}

pub(super) fn accesskit_class(class: KucInteractionActionClass) -> AccessKitTargetClass {
    match class {
        KucInteractionActionClass::TextSurfaceContextTarget => {
            AccessKitTargetClass::TextSurfaceContextTarget
        }
        KucInteractionActionClass::GlobalActionMenu => AccessKitTargetClass::GlobalActionMenu,
        KucInteractionActionClass::GlobalAction => AccessKitTargetClass::GlobalAction,
        KucInteractionActionClass::TextInput => AccessKitTargetClass::TextInput,
        KucInteractionActionClass::Toolbar => AccessKitTargetClass::Toolbar,
        KucInteractionActionClass::FloatingToolbar => AccessKitTargetClass::FloatingToolbar,
        KucInteractionActionClass::DropdownTrigger => AccessKitTargetClass::DropdownTrigger,
        KucInteractionActionClass::DropdownItem => AccessKitTargetClass::DropdownItem,
        KucInteractionActionClass::SearchControl => AccessKitTargetClass::SearchControl,
        KucInteractionActionClass::ContextMenuItem => AccessKitTargetClass::ContextMenuItem,
        KucInteractionActionClass::StatusBarSegment => AccessKitTargetClass::StatusBarSegment,
        KucInteractionActionClass::DiagnosticsScope => AccessKitTargetClass::DiagnosticsScope,
        KucInteractionActionClass::DiagnosticsSeverityFilter => {
            AccessKitTargetClass::DiagnosticsSeverityFilter
        }
        KucInteractionActionClass::DiagnosticsItem => AccessKitTargetClass::DiagnosticsItem,
        KucInteractionActionClass::DiagnosticsFix => AccessKitTargetClass::DiagnosticsFix,
    }
}

pub(super) fn center(bounds: crate::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}

#[path = "targets/append_targets_target.rs"]
mod append_targets_target;
pub(super) use append_targets_target::{
    append_search_targets, append_text_surface_context_target, append_toolbar_targets, evidence_for,
};
