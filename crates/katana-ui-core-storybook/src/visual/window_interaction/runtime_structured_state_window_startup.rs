use super::{RuntimeStructuredUpdate, StartupStateRuntimeState, WindowControlRuntimeState};

const fn startup_error_label(error: bool) -> &'static str {
    if error { "retry=true" } else { "retry=false" }
}

const fn startup_retry_label(retried: bool) -> &'static str {
    if retried {
        "retry=requested"
    } else {
        "retry=ignored"
    }
}

fn startup_state_set_error_changed() -> bool {
    use katana_ui_core::molecule::structured::startup_state_panel::{
        StartupState, StartupStatePanel, StartupStatePanelAction, StartupStatePanelEvent,
    };

    let mut panel = StartupStatePanel::new("Startup");
    let events = panel.apply_action(StartupStatePanelAction::SetState(StartupState::error(
        "Could not open workspace",
        true,
        true,
    )));
    matches!(
        events.as_slice(),
        [StartupStatePanelEvent::StartupStateChanged {
            from: StartupState::Idle,
            to: StartupState::Error { retry: true, .. }
        }]
    )
}

fn startup_state_retry_event() -> bool {
    use katana_ui_core::molecule::structured::startup_state_panel::{
        StartupState, StartupStatePanel, StartupStatePanelAction, StartupStatePanelEvent,
    };

    let mut panel = StartupStatePanel::new("Startup").state(StartupState::error(
        "Could not open workspace",
        true,
        true,
    ));
    let events = panel.apply_action(StartupStatePanelAction::Retry);
    events == [StartupStatePanelEvent::StartupRetried]
}

#[cfg(test)]
#[path = "runtime_structured_state_window_startup/tests.rs"]
mod tests;

#[path = "runtime_structured_state_window_startup/control_window_label.rs"]
mod control_window_label;

#[cfg(test)]
use control_window_label::{
    window_control_close_label, window_control_restore_label, window_control_visibility_label,
};
