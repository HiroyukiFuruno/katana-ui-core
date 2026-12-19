use super::support::*;

use super::*;

const COMMAND_ROOT_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(640.0, 480.0);

pub(super) fn accesskit_node(
    output: &egui::FullOutput,
    label: &str,
    role: egui::accesskit::Role,
) -> (egui::accesskit::NodeId, egui::Rect) {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == role && node.label() == Some(label))
                    .then(|| {
                        node.bounds().map(|bounds| {
                            (
                                *node_id,
                                egui::Rect::from_min_max(
                                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                                ),
                            )
                        })
                    })
                    .flatten()
            })
        })
        .unwrap_or_else(|| {
            let labels = output
                .platform_output
                .accesskit_update
                .as_ref()
                .map(|update| {
                    update
                        .nodes
                        .iter()
                        .filter_map(|(_, node)| node.label().map(str::to_owned))
                        .collect::<Vec<_>>()
                });
            panic!("AccessKit node `{label}` is absent; labels={labels:?}")
        })
}

pub(super) fn run_command_root_frame_result(
    context: &egui::Context,
    root: &mut super::SanitizedDocumentRoot,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    Result<super::SanitizedDocumentRootFrame, SanitizedDocumentRootFactoryError>,
) {
    let mut frame = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                COMMAND_ROOT_VIEWPORT_SIZE,
            )),
            events,
            ..egui::RawInput::default()
        },
        |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                frame = Some(root.show(ui));
            });
        },
    );
    output.textures_delta.clear();
    (output, frame.expect("command frame result exists"))
}

pub(super) fn assert_command_forwarded_once(
    frame: &super::SanitizedDocumentRootFrame,
    calls: &Rc<RefCell<usize>>,
    forwarder: &mut RecordingForwarder,
) {
    assert_eq!(frame.output.events().event_cardinality(), 0);
    assert_eq!(
        frame.command_events.borrow().as_ref().map_or(0, Vec::len),
        1
    );
    let receipt = frame
        .forward_events_once(forwarder)
        .expect("command forwards");
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(receipt.event_cardinality(), 1);
    assert_eq!(forwarder.calls, 1);
    for (name, debug) in [
        ("frame", format!("{frame:?}")),
        (
            "transport",
            forwarder.transport_debug.clone().expect("transport debug"),
        ),
        ("receipt", format!("{receipt:?}")),
    ] {
        for forbidden in [
            "直接 日本語",
            "選択 日本語",
            "⭐️",
            "👩‍💻",
            "direct-target-secret",
            "dropdown-target-secret",
        ] {
            assert!(
                !debug.contains(forbidden),
                "{name} leaked `{forbidden}`: {debug}"
            );
        }
    }
    assert_eq!(
        frame.forward_events_once(forwarder),
        Err(SanitizedDocumentRootEventForwardError::AlreadyConsumed)
    );
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(forwarder.calls, 1);
}

#[path = "command_support/command_input_node.rs"]
mod command_input_node;
pub(super) use command_input_node::{
    command_input, command_input_with_callbacks, command_node, context_menu_node,
    floating_command_input, input_with_one_tab, run_command_root_frame,
};
