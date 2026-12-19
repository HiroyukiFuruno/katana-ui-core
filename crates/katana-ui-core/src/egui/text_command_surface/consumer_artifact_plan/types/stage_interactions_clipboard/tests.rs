use super::super::super::{
    ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardResponse, ConsumerArtifactLeafId,
};
use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
};

fn retained_root() -> EguiTextCommandSurfaceHostRoot {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue_consumer_artifact()
        .expect("consumer artifact scenario issues");
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("scenario lease"))
        .expect("root retains")
}

struct AcknowledgingClipboardPort {
    delivered: Option<ConsumerArtifactClipboardOperation>,
}

impl ConsumerArtifactClipboardPort for AcknowledgingClipboardPort {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError> {
        self.delivered = Some(request.operation());
        Ok(ConsumerArtifactClipboardResponse::acknowledged(&request))
    }
}

#[test]
fn clipboard_stage_delivers_the_observed_copy_request_to_its_typed_port() {
    let mut root = retained_root();
    let mut port = AcknowledgingClipboardPort { delivered: None };
    let (_, receipt) = apply_clipboard_stage(
        &mut root,
        &egui::Context::default(),
        ConsumerArtifactLeafId::new("copy-clipboard").expect("valid leaf"),
        ConsumerArtifactClipboardOperation::Copy,
        3,
        5,
        &mut port,
    )
    .expect("copy clipboard stage completes");

    assert_eq!(
        port.delivered,
        Some(ConsumerArtifactClipboardOperation::Copy)
    );
    assert_eq!(
        receipt.operation(),
        ConsumerArtifactClipboardOperation::Copy
    );
}

#[test]
fn clipboard_stage_rejects_a_real_copy_request_when_the_stage_expects_cut() {
    let mut root = retained_root();
    let context = egui::Context::default();
    let opening = show_frame(
        &mut root,
        &context,
        raw_input(GenericInteractionClass::Selection),
    )
    .expect("selection frame");
    let _ = complete_selection(&mut root, &context, opening).expect("selection completes");
    let request = show_frame(
        &mut root,
        &context,
        clipboard_input(ConsumerArtifactClipboardOperation::Copy),
    )
    .expect("copy request frame");
    let mut port = AcknowledgingClipboardPort { delivered: None };

    let error = finish_clipboard_stage(
        &mut root,
        &context,
        request,
        ClipboardStageMetadata {
            leaf: ConsumerArtifactLeafId::new("wrong-clipboard-operation").expect("valid leaf"),
            operation: ConsumerArtifactClipboardOperation::Cut,
            root_revision: 3,
            nonce: 5,
        },
        &mut port,
    )
    .expect_err("copy request must not satisfy a cut stage");

    assert!(
        error
            .to_string()
            .contains("clipboard input emitted a different operation"),
        "unexpected clipboard stage error: {error}"
    );
    assert_eq!(port.delivered, None);
}

#[test]
fn clipboard_operations_produce_matching_typed_egui_events() {
    for (operation, expected) in [
        (
            ConsumerArtifactClipboardOperation::Copy,
            TextSurfaceClipboardOperation::Copy,
        ),
        (
            ConsumerArtifactClipboardOperation::Cut,
            TextSurfaceClipboardOperation::Cut,
        ),
        (
            ConsumerArtifactClipboardOperation::Paste,
            TextSurfaceClipboardOperation::Paste,
        ),
    ] {
        assert_eq!(to_text_surface_operation(operation), expected);
        let input = clipboard_input(operation);
        let expected = match operation {
            ConsumerArtifactClipboardOperation::Copy => {
                matches!(input.events.as_slice(), [egui::Event::Copy])
            }
            ConsumerArtifactClipboardOperation::Cut => {
                matches!(input.events.as_slice(), [egui::Event::Cut])
            }
            ConsumerArtifactClipboardOperation::Paste => matches!(
                input.events.as_slice(),
                [egui::Event::Paste(value)] if value.is_empty()
            ),
        };
        assert!(expected, "clipboard input must match {operation:?}");
    }
}
