use super::{
    ConsumerArtifactPlanError, EguiTextCommandSurfaceHostRoot, GenericInteractionClass,
    KucInteractionActionClass, interaction_error, raw_input,
};
use crate::egui::diagnostics_list::DiagnosticsTargetIdentity;
use crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

pub(super) fn activate(
    root: &mut EguiTextCommandSurfaceHostRoot,
    context: &egui::Context,
    frame: EguiTextCommandSurfaceHostRootFrame,
    key: &str,
) -> Result<EguiTextCommandSurfaceHostRootFrame, ConsumerArtifactPlanError> {
    let mut request = frame
        .interaction_locator()
        .request_accesskit_activation(
            &DiagnosticsTargetIdentity::scope(key),
            KucInteractionActionClass::DiagnosticsScope,
        )
        .map_err(interaction_error)?;
    let mut input = raw_input(GenericInteractionClass::DiagnosticsScopeActivation);
    request
        .apply_to_raw_input_once(&mut input)
        .map_err(interaction_error)?;
    let target = activation_target(&input.events);
    context.enable_accesskit();
    let (applied, output) = super::super::execution_frame::show_with_output(root, context, input)?;
    let selected = output
        .accesskit_update
        .iter()
        .flat_map(|tree| &tree.nodes)
        .any(|(id, node)| Some(*id) == target && node.is_selected() == Some(true));
    verify(
        key,
        applied.selected_diagnostics_scope().as_deref(),
        selected,
    )?;
    Ok(applied)
}

fn activation_target(events: &[egui::Event]) -> Option<egui::accesskit::NodeId> {
    match events {
        [egui::Event::AccessKitActionRequest(request)] => Some(request.target_node),
        _ => None,
    }
}

fn verify(
    key: &str,
    observed: Option<&str>,
    selected: bool,
) -> Result<(), ConsumerArtifactPlanError> {
    if selected && observed == Some(key) {
        Ok(())
    } else {
        Err(interaction_error(
            "expected one matching scope selection and selected AccessKit node",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scope_requires_matching_event_and_tree() {
        assert_eq!(activation_target(&[egui::Event::Copy]), None);
        let key = "a";
        assert!(verify("b", Some(key), true).is_err());
        assert!(verify("a", Some(key), false).is_err());
        assert!(verify("a", None, true).is_err());
        assert!(verify("a", Some(key), true).is_ok());
    }
}
