use katana_ui_core::interaction::{MotionPrimitiveKind, MotionSpec, ReducedMotionPolicy};

use katana_ui_core::molecule::structured::startup_state_panel::{
    StartupState, StartupStatePanel, StartupStatePanelAction, StartupStatePanelEvent,
    StartupStatePanelOptions,
};

use katana_ui_core::render_model::{
    UiAnimationState, UiNodeKind, UiProgressMode, UiTree, UiVisualRole,
};

const PROGRESS_OVER_MAX: u8 = 250;

const PROGRESS_CLAMPED_MAX: u8 = 100;

#[test]
fn set_state_retry_and_cancel_emit_typed_events() {
    let mut panel = StartupStatePanel::new("Startup");
    let loading = panel.apply_action(StartupStatePanelAction::SetState(StartupState::loading(
        Some(42),
        Some("Loading workspace"),
    )));
    let error = panel.apply_action(StartupStatePanelAction::SetState(StartupState::error(
        "Could not open workspace",
        true,
        true,
    )));
    let idle = panel.apply_action(StartupStatePanelAction::SetState(StartupState::Idle));
    let retried = panel.apply_action(StartupStatePanelAction::Retry);
    let canceled = panel.apply_action(StartupStatePanelAction::Cancel);

    assert!(matches!(
        loading.as_slice(),
        [StartupStatePanelEvent::StartupStateChanged {
            from: StartupState::Idle,
            to: StartupState::Loading { .. }
        }]
    ));
    assert!(matches!(
        error.as_slice(),
        [StartupStatePanelEvent::StartupStateChanged {
            from: StartupState::Loading { .. },
            to: StartupState::Error { .. }
        }]
    ));
    assert_eq!(
        idle.as_slice(),
        &[StartupStatePanelEvent::StartupStateChanged {
            from: StartupState::error("Could not open workspace", true, true),
            to: StartupState::Idle
        }]
    );
    assert_eq!(
        retried.as_slice(),
        &[StartupStatePanelEvent::StartupRetried]
    );
    assert_eq!(
        canceled.as_slice(),
        &[StartupStatePanelEvent::StartupCanceled]
    );
    assert!(
        panel
            .apply_action(StartupStatePanelAction::SetState(StartupState::Idle))
            .is_empty()
    );
    assert!(
        panel
            .apply_action(StartupStatePanelAction::SetReducedMotion(true))
            .is_empty()
    );

    let custom_motion = MotionSpec::new(
        MotionPrimitiveKind::Fade,
        50,
        0,
        ReducedMotionPolicy::Respect,
    );
    let options = StartupStatePanelOptions::default().motion(custom_motion.clone());
    assert_eq!(custom_motion, options.motion);
}

#[path = "startup_state_panel_contract/loading_role_progress.rs"]
mod loading_role_progress;
