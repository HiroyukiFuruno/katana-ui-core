use super::{EguiTextCommandSurfaceRootEventBatch, dispatcher};

pub(in super::super) fn build_event_batch(
    output: &mut super::super::super::types::EguiTextCommandSurfaceOutput,
    source_address_submission_port: Option<
        super::super::super::source_address_projection_lease::SourceAddressSubmissionPortHandle,
    >,
    global_actions: Vec<super::super::KucGlobalActionEvent>,
) -> Result<EguiTextCommandSurfaceRootEventBatch, String> {
    dispatcher::RootEventDispatcher::build_event_batch(
        output,
        source_address_submission_port,
        global_actions,
    )
}
