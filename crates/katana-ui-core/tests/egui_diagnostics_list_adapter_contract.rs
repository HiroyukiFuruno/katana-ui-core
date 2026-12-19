#![cfg(feature = "egui")]

use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};

use katana_ui_core::egui::diagnostics_list::{
    DiagnosticsListPaintOperationKind, DiagnosticsTargetIdentity, EguiDiagnosticsListAdapter,
    EguiDiagnosticsListError,
};

use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionSelector,
};

use katana_ui_core::molecule::{
    CodeDiff, CodeDiffLine, CodeDiffLineKind, DiagnosticAction, DiagnosticFixPreview, DiagnosticId,
    DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList, DiagnosticsListAction,
    DiagnosticsListEvent,
};

use katana_ui_core::text_raster::PlatformTextRasterError;

#[test]
fn pointer_disclosure_opens_and_closes_with_one_generic_event() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiDiagnosticsListAdapter::new("diagnostics-pointer-disclosure")
        .map_err(|error| error.to_string())?;
    let mut diagnostics = diagnostics();
    let (initial, _) = frame(&context, &mut adapter, &mut diagnostics, Vec::new())?;
    let bounds = initial
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some("展開"))
                    .then(|| node.bounds())
                    .flatten()
            })
        })
        .ok_or_else(|| "visible item disclosure bounds".to_string())?;
    let point = egui::pos2(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    let (_, pressed) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    )?;
    assert!(pressed.is_empty());
    let (_, opened) = frame(
        &context,
        &mut adapter,
        &mut diagnostics,
        vec![
            egui::Event::PointerMoved(point),
            egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    )?;
    assert_eq!(
        opened,
        vec![DiagnosticsListEvent::DiagnosticFixPreviewToggled {
            id: katana_ui_core::molecule::DiagnosticId::new("error"),
            expanded: true,
        }]
    );
    assert!(
        diagnostics
            .render_snapshot()
            .state
            .expanded_ids
            .contains(&katana_ui_core::molecule::DiagnosticId::new("error"))
    );
    Ok(())
}

#[path = "egui_diagnostics_list_adapter_contract/accesskit_rejects_scope.rs"]
mod accesskit_rejects_scope;
use accesskit_rejects_scope::{accesskit_click, accesskit_node};

#[path = "egui_diagnostics_list_adapter_contract/accesskit_scroll.rs"]
mod accesskit_scroll;
use accesskit_scroll::accesskit_scroll;

#[path = "egui_diagnostics_list_adapter_contract/raster_plan_contains_japanese.rs"]
mod raster_plan_contains_japanese;

#[path = "egui_diagnostics_list_adapter_contract/accesskit.rs"]
mod accesskit;

#[path = "egui_diagnostics_list_adapter_contract/accesskit_scope.rs"]
mod accesskit_scope;

#[path = "egui_diagnostics_list_adapter_contract/diagnostics_display_list.rs"]
mod diagnostics_display_list;
use diagnostics_display_list::{diagnostics, many_diagnostics, scoped_diagnostics};

#[path = "egui_diagnostics_list_adapter_contract/frame_raster_accesskit.rs"]
mod frame_raster_accesskit;
use frame_raster_accesskit::{
    assert_disabled_accesskit_request, frame, frame_at_pointer, frame_with_enabled,
    frame_with_raster_surface,
};

#[path = "egui_diagnostics_list_adapter_contract/accesskit_disabled_once.rs"]
mod accesskit_disabled_once;

#[path = "egui_diagnostics_list_adapter_contract/diagnostics.rs"]
mod diagnostics;

#[path = "egui_diagnostics_list_adapter_contract/disclosure_supports_pointer_keyboard.rs"]
mod disclosure_supports_pointer_keyboard;

#[path = "egui_diagnostics_list_adapter_contract/retained_viewport_scrolls_many.rs"]
mod retained_viewport_scrolls_many;
