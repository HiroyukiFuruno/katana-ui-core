use super::{
    ALIGN_CENTER_PAGE, COLUMN_PAGE, GRID_PAGE, PANEL_PAGE, ROW_PAGE, STACK_PAGE,
    StorybookLiveInteractionScenario, align_center_focus_scenario, align_center_hover_scenario,
    align_center_keyboard_scenario, align_center_resize_scenario, column_focus_scenario,
    column_hover_scenario, column_keyboard_scenario, column_resize_scenario, grid_focus_scenario,
    grid_hover_scenario, grid_keyboard_scenario, grid_resize_scenario, panel_focus_scenario,
    panel_hover_scenario, panel_keyboard_scenario, panel_resize_scenario, row_focus_scenario,
    row_hover_scenario, row_keyboard_scenario, row_resize_scenario, stack_focus_scenario,
    stack_hover_scenario, stack_keyboard_scenario, stack_resize_scenario,
};

pub(super) fn scenarios(page: &'static str) -> Option<Vec<StorybookLiveInteractionScenario>> {
    let scenarios = match page {
        PANEL_PAGE => vec![
            panel_hover_scenario(),
            panel_focus_scenario(),
            panel_keyboard_scenario(),
            panel_resize_scenario(),
        ],
        ROW_PAGE => vec![
            row_hover_scenario(),
            row_focus_scenario(),
            row_keyboard_scenario(),
            row_resize_scenario(),
        ],
        COLUMN_PAGE => vec![
            column_hover_scenario(),
            column_focus_scenario(),
            column_keyboard_scenario(),
            column_resize_scenario(),
        ],
        STACK_PAGE => vec![
            stack_hover_scenario(),
            stack_focus_scenario(),
            stack_keyboard_scenario(),
            stack_resize_scenario(),
        ],
        GRID_PAGE => vec![
            grid_hover_scenario(),
            grid_focus_scenario(),
            grid_keyboard_scenario(),
            grid_resize_scenario(),
        ],
        ALIGN_CENTER_PAGE => vec![
            align_center_hover_scenario(),
            align_center_focus_scenario(),
            align_center_keyboard_scenario(),
            align_center_resize_scenario(),
        ],
        _ => return None,
    };
    Some(scenarios)
}
