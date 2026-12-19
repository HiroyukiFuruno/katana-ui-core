use super::super::execution_frame::{
    ArtifactStageDispatcher, artifact_stage_dispatch_error, map_forwarding_error,
};
use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventBatchDispatchError,
    EguiTextCommandSurfaceRootEventBatchForwardError, KucRootEventBatchDispatcher,
};

#[test]
fn artifact_stage_dispatcher_accepts_every_generic_event_class() {
    let mut dispatcher = ArtifactStageDispatcher;
    assert_eq!(dispatcher.dispatch_text_events(Vec::new()), Ok(()));
    assert_eq!(dispatcher.dispatch_toolbar_events(Vec::new()), Ok(()));
    assert_eq!(dispatcher.dispatch_floating_events(Vec::new()), Ok(()));
    assert_eq!(dispatcher.dispatch_search_events(Vec::new()), Ok(()));
    assert_eq!(dispatcher.dispatch_context_menu_events(Vec::new()), Ok(()));
}

#[test]
fn forwarding_error_is_mapped_to_artifact_error() {
    assert!(matches!(
        map_forwarding_error(EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed),
        ConsumerArtifactPlanError::Artifact(message) if message.contains("AlreadyConsumed")
    ));
}

#[test]
fn artifact_stage_dispatch_error_reports_opaque_host_effect_rejection() {
    assert!(
        artifact_stage_dispatch_error(
            EguiTextCommandSurfaceRootEventBatchDispatchError::OpaqueHostEffect
        )
        .contains("OpaqueHostEffect")
    );
}
