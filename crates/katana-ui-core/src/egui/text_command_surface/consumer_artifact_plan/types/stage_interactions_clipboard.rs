use super::super::{
    ConsumerArtifactClipboardOperation, ConsumerArtifactClipboardPort,
    ConsumerArtifactClipboardReceipt, ConsumerArtifactClipboardRequest, ConsumerArtifactPlanError,
    EguiTextCommandSurfaceHostRoot, GenericInteractionClass,
};
use super::{complete_selection, interaction_error, raw_input, show_frame};
use crate::text_surface::TextSurfaceClipboardOperation;

struct ClipboardStageMetadata {
    leaf: super::super::ConsumerArtifactLeafId,
    operation: ConsumerArtifactClipboardOperation,
    root_revision: u64,
    nonce: u64,
}

pub(in super::super) fn apply_clipboard_stage(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    leaf: super::super::ConsumerArtifactLeafId,
    operation: ConsumerArtifactClipboardOperation,
    root_revision: u64,
    nonce: u64,
    port: &mut dyn ConsumerArtifactClipboardPort,
) -> Result<
    (
        crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        ConsumerArtifactClipboardReceipt,
    ),
    ConsumerArtifactPlanError,
> {
    let opening = show_frame(root, context, raw_input(GenericInteractionClass::Selection))?;
    let _ = complete_selection(root, context, opening)?;
    let request = show_frame(root, context, clipboard_input(operation))?;
    finish_clipboard_stage(
        root,
        context,
        request,
        ClipboardStageMetadata {
            leaf,
            operation,
            root_revision,
            nonce,
        },
        port,
    )
}

fn finish_clipboard_stage(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    request: crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    metadata: ClipboardStageMetadata,
    port: &mut dyn ConsumerArtifactClipboardPort,
) -> Result<
    (
        crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
        ConsumerArtifactClipboardReceipt,
    ),
    ConsumerArtifactPlanError,
> {
    let (observed, selection_start, selection_end) = request
        .artifact_clipboard_request()
        .ok_or_else(|| interaction_error("clipboard input did not emit a typed request"))?;
    if observed != to_text_surface_operation(metadata.operation) {
        return Err(interaction_error(
            "clipboard input emitted a different operation",
        ));
    }
    let typed_request = ConsumerArtifactClipboardRequest::new(
        metadata.leaf,
        metadata.operation,
        selection_start,
        selection_end,
        metadata.root_revision,
        metadata.nonce,
    );
    let mut response = port
        .deliver(typed_request.clone())
        .map_err(|error| ConsumerArtifactPlanError::ClipboardPort(error.to_string()))?;
    if response.operation() != metadata.operation
        || response.request_nonce() != typed_request.nonce()
    {
        return Err(ConsumerArtifactPlanError::StaleClipboardResponse);
    }
    let before = request.record().record_hash().to_owned();
    root.apply_artifact_clipboard_response(observed, response.take_paste_text())
        .map_err(interaction_error)?;
    let applied = show_frame(root, context, raw_input(GenericInteractionClass::Selection))?;
    let receipt = ConsumerArtifactClipboardReceipt::new(
        metadata.operation,
        selection_start,
        selection_end,
        before != applied.record().record_hash(),
    );
    Ok((applied, receipt))
}

fn clipboard_input(operation: ConsumerArtifactClipboardOperation) -> egui::RawInput {
    let mut input = raw_input(GenericInteractionClass::Clipboard);
    input.events.push(match operation {
        ConsumerArtifactClipboardOperation::Copy => egui::Event::Copy,
        ConsumerArtifactClipboardOperation::Cut => egui::Event::Cut,
        ConsumerArtifactClipboardOperation::Paste => egui::Event::Paste(String::new()),
    });
    input
}

const fn to_text_surface_operation(
    operation: ConsumerArtifactClipboardOperation,
) -> TextSurfaceClipboardOperation {
    match operation {
        ConsumerArtifactClipboardOperation::Copy => TextSurfaceClipboardOperation::Copy,
        ConsumerArtifactClipboardOperation::Cut => TextSurfaceClipboardOperation::Cut,
        ConsumerArtifactClipboardOperation::Paste => TextSurfaceClipboardOperation::Paste,
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{
        ConsumerArtifactClipboardPortError, ConsumerArtifactClipboardResponse,
        ConsumerArtifactLeafId,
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
}
