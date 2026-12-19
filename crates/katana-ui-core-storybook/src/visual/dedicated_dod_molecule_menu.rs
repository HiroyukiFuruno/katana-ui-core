use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const PANEL_X: usize = 26;

const PANEL_Y: usize = 26;

const PANEL_WIDTH: usize = 210;

const PANEL_HEIGHT: usize = 86;

const ROW_X: usize = PANEL_X + 10;

const FIRST_ROW_Y: usize = PANEL_Y + 12;

const ROW_WIDTH: usize = PANEL_WIDTH - 20;

const ROW_HEIGHT: usize = 22;

const ROW_GAP: usize = 8;

const ROW_TEXT_X_OFFSET: usize = 10;

const ROW_TEXT_Y_OFFSET: usize = 7;

const MENU_BLOCK_COUNT: usize = 3;

const SHORTCUT_PRESET_INDEX: usize = 1;

const DISABLED_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

const STATUS_X: usize = PANEL_X + PANEL_WIDTH + 18;

const STATUS_Y: usize = FIRST_ROW_Y + 4;

pub(super) fn first_row_rect(component: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        component.x + ROW_X,
        component.y + FIRST_ROW_Y,
        ROW_WIDTH,
        ROW_HEIGHT,
    )
}

pub(super) fn second_row_rect(component: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        component.x + ROW_X,
        component.y + FIRST_ROW_Y + ROW_HEIGHT + ROW_GAP,
        ROW_WIDTH,
        ROW_HEIGHT,
    )
}

#[cfg(test)]
mod tests {
    use super::menu_status_label;
    use crate::visual::render_context::ScenarioContext;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn selected_first_menu_row_reports_open_callback() {
        let mut state = StorybookScreenState::default();
        state.selection.select_selected_index = Some(0);

        assert_eq!(
            "callback: open",
            menu_status_label(ScenarioContext::for_test("menu", 0, &state))
        );
    }
}

#[path = "dedicated_dod_molecule_menu/row_menu_fill.rs"]
mod row_menu_fill;
pub(super) use row_menu_fill::menu;

#[cfg(test)]
use row_menu_fill::menu_status_label;
