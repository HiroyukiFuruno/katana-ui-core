use super::context_menu_surface_integration_support::ContextMenuEvidence;

#[path = "context_menu_surface_storybook_runner_state.rs"]
mod context_menu_surface_storybook_runner_state;
#[cfg(test)]
#[path = "context_menu_surface_storybook_runner_tests.rs"]
mod context_menu_surface_storybook_runner_tests;

use context_menu_surface_storybook_runner_state::ContextMenuStorybookState;

pub(super) fn run_storybook_context_menu() -> Result<ContextMenuEvidence, Box<dyn std::error::Error>>
{
    let mut state = ContextMenuStorybookState::new()?;
    let mut evidence = state.open_pointer_menu()?;
    state.exercise_typeahead_disabled_and_submenu(&mut evidence)?;
    state.assert_keyboard_and_accesskit_closures()?;
    Ok(evidence)
}
