use super::{EguiSourceAddressStripAdapter, EguiSourceAddressStripOutput};

use crate::atom::{TextAreaEvent, TextAreaKeyChord, TextAreaValidationError};

use crate::egui::source_address_strip::SourceAddressFrameEventClass;

use crate::egui::source_address_strip::SourceAddressPaintOperationKind;

use crate::egui::source_address_strip::SourceAddressRenderStyle;

use crate::molecule::structured::source_address_strip::{
    SourceAddressAction, SourceAddressPresentation, SourceAddressStrip,
};

use crate::text_surface::TextSurfaceEvent;

const SCREEN_SIZE: egui::Vec2 = egui::vec2(420.0, 80.0);

#[test]
fn source_address_adapter_text_surface_events_are_dispatched_to_output() {
    let adapter = EguiSourceAddressStripAdapter::new("source-address-dispatch-test")
        .expect("adapter should initialize");
    let mut strip = strip();
    let mut output = EguiSourceAddressStripOutput {
        event_classes: Vec::new(),
        submissions: Vec::new(),
    };

    adapter.apply_text_surface_events(
        &mut output,
        &mut strip,
        &[
            TextSurfaceEvent::FocusChanged(true),
            TextSurfaceEvent::TextArea(TextAreaEvent::Change("next".to_owned())),
            TextSurfaceEvent::TextArea(TextAreaEvent::Submit("value".to_owned())),
        ],
    );

    assert!(
        output
            .event_classes
            .contains(&SourceAddressFrameEventClass::Focused)
    );
    assert!(
        output
            .event_classes
            .contains(&SourceAddressFrameEventClass::Submitted)
    );
    assert!(
        output
            .event_classes
            .iter()
            .any(|event| matches!(event, SourceAddressFrameEventClass::DraftChanged))
    );
    let submissions = output.take_submissions();
    assert_eq!(submissions.len(), 1);
    assert_eq!(
        submissions.into_iter().next().map(|item| item.into_draft()),
        Some("next".to_owned())
    );
}

#[test]
fn source_address_replaces_retained_button_texture_when_label_color_changes() {
    let context = egui::Context::default();
    let mut adapter = EguiSourceAddressStripAdapter::new("source-address-label-color")
        .expect("adapter should initialize");
    let mut strip = strip();
    let standard = SourceAddressRenderStyle::default();
    let mut recolored = standard.clone();
    recolored.label_color_rgba = [24, 181, 207, 255];

    let mut first = context.run_ui(egui::RawInput::default(), |ui| {
        adapter
            .show_with_style(ui, &mut strip, &standard)
            .expect("standard label should render");
    });
    let first_identity = button_texture_identity(&adapter).to_owned();
    first.textures_delta.clear();

    let mut second = context.run_ui(egui::RawInput::default(), |ui| {
        adapter
            .show_with_style(ui, &mut strip, &recolored)
            .expect("recolored label should render");
    });
    let second_identity = button_texture_identity(&adapter);

    assert_ne!(first_identity, second_identity);
    assert!(!second.textures_delta.set.is_empty());
    second.textures_delta.clear();
}

fn button_texture_identity(adapter: &EguiSourceAddressStripAdapter) -> &str {
    adapter
        .artifact_paint_plan()
        .expect("source-address frame should produce a paint plan")
        .operations
        .iter()
        .find_map(|operation| match &operation.kind {
            SourceAddressPaintOperationKind::Texture { texture, .. } => {
                Some(texture.identity.as_str())
            }
            SourceAddressPaintOperationKind::Fill { .. }
            | SourceAddressPaintOperationKind::Input(_) => None,
        })
        .expect("source-address frame should contain a button texture")
}

#[path = "adapter_tests/address_source_adapter.rs"]
mod address_source_adapter;
use address_source_adapter::strip;
