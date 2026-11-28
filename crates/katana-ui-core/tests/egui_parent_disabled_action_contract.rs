#![cfg(feature = "egui")]

use katana_ui_core::egui::source_address_strip::{
    EguiSourceAddressStripAdapter, SourceAddressFrameEventClass,
};
use katana_ui_core::egui::status_bar::EguiStatusBarAdapter;
use katana_ui_core::molecule::structured::source_address_strip::{
    SourceAddressEntry, SourceAddressPresentation, SourceAddressStrip,
};
use katana_ui_core::molecule::{StatusBar, StatusBarEvent, StatusBarMode, StatusBarSegment};

fn frame<T>(
    context: &egui::Context,
    enabled: bool,
    events: Vec<egui::Event>,
    mut render: impl FnMut(&mut egui::Ui) -> Result<T, String>,
) -> Result<(egui::FullOutput, T), String> {
    let mut receipt = None;
    let mut output = context.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 120.0),
            )),
            ..Default::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| receipt = Some(render(ui)));
            });
        },
    );
    output.textures_delta.clear();
    Ok((output, receipt.ok_or("missing adapter output")??))
}

fn button(output: &egui::FullOutput, label: &str) -> Result<egui::accesskit::NodeId, String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .ok_or_else(|| format!("missing node: {label}"))
}

fn assert_disabled(output: &egui::FullOutput, node: egui::accesskit::NodeId) {
    assert!(
        output
            .platform_output
            .accesskit_update
            .as_ref()
            .is_some_and(|update| {
                update
                    .nodes
                    .iter()
                    .any(|(id, value)| *id == node && value.is_disabled())
            })
    );
}

fn click(node: egui::accesskit::NodeId) -> Vec<egui::Event> {
    vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: node,
            data: None,
        },
    )]
}

#[test]
fn parent_disabled_source_address_rejects_accesskit_history_open() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter = EguiSourceAddressStripAdapter::new("parent-disabled-address")
        .map_err(|error| error.to_string())?;
    let mut strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "Address", "Input", "Address",
    ));
    strip.set_history(vec![SourceAddressEntry::new(
        SourceAddressPresentation::new("Previous", "Previous", "Previous"),
        b"opaque",
    )]);
    let mut render = |ui: &mut egui::Ui| {
        adapter
            .show(ui, &mut strip)
            .map_err(|error| error.to_string())
    };
    let (initial, _) = frame(&context, true, vec![], &mut render)?;
    let node = button(&initial, "履歴を開く")?;
    let (disabled_output, disabled) = frame(&context, false, click(node), &mut render)?;
    assert_disabled(&disabled_output, node);
    assert!(
        disabled.event_classes().is_empty(),
        "disabled address dispatched AX action"
    );
    let (_, enabled) = frame(&context, true, click(node), &mut render)?;
    assert_eq!(
        enabled.event_classes(),
        &[SourceAddressFrameEventClass::HistoryOpened]
    );
    let (_, following) = frame(&context, true, vec![], &mut render)?;
    assert!(following.event_classes().is_empty());
    assert!(strip.history_open());
    Ok(())
}

#[test]
fn parent_disabled_status_rejects_accesskit_segment_activation() -> Result<(), String> {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut adapter =
        EguiStatusBarAdapter::new("parent-disabled-status").map_err(|error| error.to_string())?;
    let mut status = StatusBar::new("Status")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("action", "Action")
                .interactive(true)
                .accessibility_label("Run action"),
        );
    let mut render = |ui: &mut egui::Ui| {
        adapter
            .show(ui, &mut status)
            .map(|output| output.events().to_vec())
            .map_err(|error| error.to_string())
    };
    let (initial, _) = frame(&context, true, vec![], &mut render)?;
    let node = button(&initial, "Run action")?;
    let (disabled_output, disabled) = frame(&context, false, click(node), &mut render)?;
    assert_disabled(&disabled_output, node);
    assert!(disabled.is_empty(), "disabled status dispatched AX action");
    let (_, enabled) = frame(&context, true, click(node), &mut render)?;
    assert_eq!(
        enabled,
        vec![StatusBarEvent::SegmentPressed {
            id: "action".into()
        }]
    );
    let (_, following) = frame(&context, true, vec![], &mut render)?;
    assert!(following.is_empty());
    Ok(())
}
