#![cfg(feature = "egui")]

use katana_ui_core::egui::artifact_compositor::{
    ArtifactCanvasBounds, ArtifactCompositeRequest, ArtifactCompositor, ArtifactPaintPlanRef,
};

use katana_ui_core::egui::source_address_strip::{
    EguiSourceAddressStripAdapter, EguiSourceAddressStripError, EguiSourceAddressStripOutput,
    SourceAddressFrameEventClass, SourceAddressPaintOperationKind, SourceAddressRenderStyle,
    SourceAddressSubmissionForwarder,
};

use katana_ui_core::molecule::structured::source_address_strip::{
    SourceAddressAction, SourceAddressEntry, SourceAddressEvent, SourceAddressPresentation,
    SourceAddressStrip, SourceAddressSubmissionPolicy,
};

use sha2::{Digest, Sha256};

use std::cell::RefCell;

use std::convert::Infallible;

use std::rc::Rc;

use std::sync::Arc;

#[derive(Default)]
struct Forwarder(Vec<String>);

#[test]
fn direct_frame_path_with_no_accesskit_keeps_state_transitions_predictable() -> Result<(), String> {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-direct-contract")
        .map_err(|error| error.to_string())?;
    let mut source = strip();

    let (initial, initial_receipt) =
        direct_frame_with_events(&context, &mut adapter, &mut source, Vec::new())?;
    assert!(initial.platform_output.accesskit_update.is_none());
    assert!(initial_receipt.event_classes().is_empty());

    let _ = source
        .apply_action(SourceAddressAction::OpenHistory)
        .ok_or_else(|| "history action must be accepted".to_owned())?;
    let (history, history_receipt) =
        direct_frame_with_events(&context, &mut adapter, &mut source, Vec::new())?;
    assert!(history.platform_output.accesskit_update.is_none());
    assert!(source.history_open());
    assert!(history_receipt.event_classes().is_empty());

    let input_bounds = adapter
        .artifact_paint_plan()
        .and_then(|plan| {
            plan.operations.iter().find_map(|operation| {
                matches!(operation.kind, SourceAddressPaintOperationKind::Input(_))
                    .then_some(operation.clip_bounds)
            })
        })
        .ok_or_else(|| "source-address input must have a paint bound".to_owned())?;
    let input_point = egui::pos2(
        input_bounds.x as f32 + input_bounds.width as f32 / 2.0,
        input_bounds.y as f32 + input_bounds.height as f32 / 2.0,
    );
    let (_, focused) = direct_frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![
            egui::Event::PointerMoved(input_point),
            egui::Event::PointerButton {
                button: egui::PointerButton::Primary,
                pressed: true,
                pos: input_point,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                button: egui::PointerButton::Primary,
                pressed: false,
                pos: input_point,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    )?;
    assert!(
        focused
            .event_classes()
            .contains(&SourceAddressFrameEventClass::Focused),
        "direct path should be able to focus without accesskit"
    );

    let (_, typed) = direct_frame_with_events(
        &context,
        &mut adapter,
        &mut source,
        vec![egui::Event::Text("from direct path".to_owned())],
    )?;
    assert!(
        typed
            .event_classes()
            .contains(&SourceAddressFrameEventClass::DraftChanged),
        "direct text input must still emit a draft change"
    );
    Ok(())
}

#[path = "egui_source_address_strip_contract/physical_text_and_enter.rs"]
mod physical_text_and_enter;

#[path = "egui_source_address_strip_contract/only_accesskit_address.rs"]
mod only_accesskit_address;
use only_accesskit_address::{accesskit_button, accesskit_click};

#[path = "egui_source_address_strip_contract/actual_egui_entry.rs"]
mod actual_egui_entry;

#[path = "egui_source_address_strip_contract/source.rs"]
mod source;
use source::focus_source_field;

#[path = "egui_source_address_strip_contract/frame_events_raster.rs"]
mod frame_events_raster;
use frame_events_raster::{direct_frame_with_events, frame, frame_with_events, strip};

#[path = "egui_source_address_strip_contract/raster_source.rs"]
mod raster_source;
use raster_source::source_key;

#[path = "egui_source_address_strip_contract/accesskit_actual_egui.rs"]
mod accesskit_actual_egui;

#[path = "egui_source_address_strip_contract/event_surface_accesskit.rs"]
mod event_surface_accesskit;
