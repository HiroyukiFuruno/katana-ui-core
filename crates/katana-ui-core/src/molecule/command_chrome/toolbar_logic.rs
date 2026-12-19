use super::toolbar_mapping::{
    dropdown_key, map_toolbar_event, map_toolbar_violation, to_toolbar_action,
};

use super::{
    CommandChromeAction, CommandChromeContractViolation, CommandChromeDisplayMode,
    CommandChromeMeasuredAction, CommandChromeToolbar, CommandChromeToolbarAction,
    CommandChromeToolbarEvent,
};

use crate::molecule::toolbar::{
    MeasuredToolbarAction, ToolbarGroup, ToolbarInteractionAction, ToolbarKeyboardNavigator,
    ToolbarOptions, ToolbarOverflowInput, ToolbarOverflowPlan, ToolbarOverflowPlanner,
};

#[cfg(test)]
mod toolbar_options_coverage_tests {
    use super::*;

    #[test]
    fn toolbar_options_projects_valid_actions() {
        let toolbar = CommandChromeToolbar::new()
            .action(CommandChromeAction::new("first", "First"))
            .action(CommandChromeAction::new("second", "Second"));
        let debug = format!("{:?}", toolbar.toolbar_options());
        assert!(debug.contains("first"));
        assert!(debug.contains("second"));
    }
}

#[cfg(test)]
#[path = "toolbar_logic/coverage_tests.rs"]
mod coverage_tests;

trait ToolbarOptionsGroups {
    fn with_groups(self, groups: &[ToolbarGroup]) -> Self;
}

#[path = "toolbar_logic/apply_keyboard.rs"]
mod apply_keyboard;

#[path = "toolbar_logic/toolbar_options_actions.rs"]
mod toolbar_options_actions;
