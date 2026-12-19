use super::navigation_tree::TreeExpansionState;

use super::panel_scroll_state::PanelScrollOffsets;

use super::render_context::ScenarioContext;

use super::screen_state::StorybookScreenState;

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{
    button_options, inspector_rows, layout_metrics, preview_detail, render,
    storybook_ui_option_contract,
};

use crate::StoryCatalog;

use crate::requirements::StoryRequirements;

use button_options::StorybookButtonOptionControl;

const CLIP_SUFFIX_WIDTH: usize = 3;

const COMPONENT_BODY_REPAINT_THRESHOLD: usize = 80;

const REPAINT_CONTRACT_SAMPLE_PAGES: &[&str] = &[
    "button",
    "checkbox",
    "text-input",
    "toggle",
    "progress-bar",
    "tree-view",
    "scroll-area",
];

#[test]
fn inspector_setting_rows_repaint_representative_preview_contracts() {
    for &page in REPAINT_CONTRACT_SAMPLE_PAGES {
        let mut state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };
        let before = render_state(&state);
        for (index, option) in storybook_ui_option_contract::options_for_page(page)
            .iter()
            .enumerate()
        {
            let row = option_hit_rect(page, index, *option);

            assert!(
                apply_click(&mut state, row.x + 1, row.y + 1),
                "{page} Inspector option `{}` was not clickable",
                option.setting
            );
        }
        let after = render_state(&state);
        assert!(
            component_body_pixel_diff(page, &before, &after) > COMPONENT_BODY_REPAINT_THRESHOLD,
            "{page} clicked Inspector option contracts did not repaint preview body",
        );
    }
}

fn option_hit_rect(
    page: &str,
    index: usize,
    option: storybook_ui_option_contract::StorybookUiOptionContract,
) -> layout_metrics::LayoutRect {
    if !button_options::is_button_page(page) {
        return layout_metrics::inspector_setting_row_hit_rect(index);
    }
    let Some(control) = StorybookButtonOptionControl::all()
        .iter()
        .copied()
        .find(|control| control.setting_name() == option.setting)
    else {
        return layout_metrics::inspector_setting_row_hit_rect(index);
    };
    button_options::control_rect(control)
}

fn render_state(state: &StorybookWindowState) -> super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

fn component_body_pixel_diff(page: &str, before: &super::Canvas, after: &super::Canvas) -> usize {
    let rect = preview_detail::component_action_hit_rect(page);
    let mut diff = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}

#[path = "visual_inspector_option_contract_tests/contract_option_each.rs"]
mod contract_option_each;
