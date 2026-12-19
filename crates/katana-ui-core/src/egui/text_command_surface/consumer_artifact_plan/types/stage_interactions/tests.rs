use super::*;
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRootFactory, FullTextCommandSurfaceScenarioFactory,
    FullTextCommandSurfaceScenarioId,
};

fn retained_root() -> EguiTextCommandSurfaceHostRoot {
    let scenario = FullTextCommandSurfaceScenarioFactory::new()
        .issue(FullTextCommandSurfaceScenarioId::Resting)
        .expect("scenario issues");
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(scenario.into_lease().expect("scenario lease"))
        .expect("root retains")
}

#[test]
fn clipboard_render_stage_requires_the_typed_host_port() {
    let mut root = retained_root();
    let error = render_stage(
        &mut root,
        &egui::Context::default(),
        GenericInteractionClass::Clipboard,
        "clipboard",
        None,
    )
    .expect_err("untyped clipboard stage must fail");

    assert!(
        error
            .to_string()
            .contains("clipboard stages require a typed host clipboard port")
    );
}

#[test]
fn bound_action_requires_its_activation_event() {
    assert_eq!(ensure_bound_action_event(true), Ok(()));
    assert_eq!(
        ensure_bound_action_event(false),
        Err(ConsumerArtifactPlanError::Artifact(
            "KUC interaction protocol failed: bound action did not emit an activation event"
                .to_owned(),
        ))
    );
}

#[test]
fn context_menu_requires_open_event_and_visible_state() {
    assert_eq!(ensure_context_menu_opened(true, true), Ok(()));
    assert!(matches!(
        ensure_context_menu_opened(false, true),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: context menu did not emit an opened event"
    ));
    assert!(matches!(
        ensure_context_menu_opened(true, false),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: context menu was not visible"
    ));
}

#[test]
fn viewport_resize_requires_changed_requested_dimensions() {
    assert_eq!(
        ensure_viewport_resize((1280, 720), RESIZED_VIEWPORT_DIMENSIONS),
        Ok(())
    );
    assert!(matches!(
        ensure_viewport_resize(RESIZED_VIEWPORT_DIMENSIONS, RESIZED_VIEWPORT_DIMENSIONS),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: viewport resize did not change root dimensions"
    ));
    assert!(matches!(
        ensure_viewport_resize((1280, 720), (901, 520)),
        Err(ConsumerArtifactPlanError::Artifact(message)) if message == "KUC interaction protocol failed: viewport resize did not produce the requested root dimensions"
    ));
}
