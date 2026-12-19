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
#[path = "stage_interactions_clipboard/tests.rs"]
mod tests;
