use super::{Canvas, layout_metrics};

use crate::catalog::story_map::StoryGroup;

use crate::visual::navigation_tree::{NavigationRow, TreeExpansionState, visible_rows};

use crate::visual::render;

const NAV_SAMPLE_ROW_COUNT: usize = 3;

const NAV_EXPANDABLE_SAMPLE_ROW_COUNT: usize = 2;

const NAV_DEPTH_GROUP: usize = 0;

const NAV_DEPTH_SECTION: usize = 1;

const NAV_DEPTH_PAGE: usize = 2;

const NAV_GROUP_LINE_X: usize = 54;

const NAV_SECTION_LINE_X: usize = 68;

const NAV_PAGE_LINE_X: usize = 84;

const NAV_GROUP_LABEL_X: usize = 62;

const NAV_SECTION_LABEL_X: usize = 78;

const NAV_PAGE_LABEL_X: usize = 98;

const NAV_GROUP_LABEL_SAMPLE_WIDTH: usize = 140;

const NAV_SECTION_LABEL_SAMPLE_WIDTH: usize = 140;

const NAV_PAGE_LABEL_SAMPLE_WIDTH: usize = 160;

const NAV_DISCLOSURE_INSET: usize = 4;

const NAV_DISCLOSURE_SIZE: usize = 7;

pub(super) fn require_navigation_value<T>(value: Option<T>, message: &str) -> Result<T, String> {
    value.ok_or(message.to_string())
}

pub(super) fn navigation_disclosure_center_y(row_y: usize) -> usize {
    row_y + layout_metrics::NAV_ROW_HEIGHT / 2
}

pub(super) fn render_navigation_canvas(
    show_navigation_lines: bool,
    show_navigation_text_connectors: bool,
    selected_page: &'static str,
) -> Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: "dark",
        selected_page,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: 0,
        preset_tab_scroll_x: 0,
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: crate::visual::panel_scroll_state::PanelScrollOffsets::default(),
        tree_expansion: TreeExpansionState::default(),
        show_navigation_lines,
        show_navigation_text_connectors,
        screen_state: crate::visual::screen_state::StorybookScreenState::default(),
    })
}

pub(super) fn assert_vertical_tree_segment(
    canvas: &Canvas,
    x: usize,
    from_y: usize,
    to_y: usize,
    color: u32,
) {
    assert!(
        from_y <= to_y,
        "vertical tree segment range should be non-empty",
    );
    for y in from_y..=to_y {
        assert_eq!(
            Some(color),
            pixel_at(canvas, x, y),
            "vertical tree segment should continue at ({x}, {y})",
        );
    }
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}

#[cfg(test)]
#[path = "visual_navigation_support/tests.rs"]
mod tests;

#[path = "visual_navigation_support/navigation_x_row.rs"]
mod navigation_x_row;
use navigation_x_row::is_page_row;
pub(super) use navigation_x_row::{
    navigation_connector_target_x, navigation_disclosure_center_x,
    navigation_expandable_sample_rows, navigation_horizontal_connector_sample_x,
    navigation_label_sample_width, navigation_label_x, navigation_line_x,
    navigation_next_page_row_y_after_page, navigation_row_y_and_depth_for_page,
    navigation_row_y_for_group, navigation_row_y_for_section, navigation_row_y_for_section_page,
    navigation_sample_rows, navigation_text_connector_sample_x,
};
