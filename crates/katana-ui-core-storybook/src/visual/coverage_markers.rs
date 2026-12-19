use super::coverage_legacy_preview::legacy_preview_signature_stats;

use super::render_context::ScenarioContext;

use super::screen_state::StorybookScreenState;

use super::{
    inspector_rows, layout_metrics, navigation_tree, palette, panel_scroll_state, panel_scrollbars,
    preview_contract_rows, preview_detail, render, scrollbar,
};

use crate::DEFAULT_STORYBOOK_PAGE;

use crate::catalog::StoryExample;

const MIN_NAV_COLLAPSE_DIFF: usize = 1_000;

const LEGACY_DETAIL_TABLE_Y: usize = 398;

const LEGACY_DETAIL_TABLE_SAMPLE_OFFSET: usize = 10;

const PANEL_PREVIEW_SLOT_X: usize = 174;

const PANEL_PREVIEW_SLOT_Y: usize = 64;

const PANEL_PREVIEW_SLOT_WIDTH: usize = 296;

const PANEL_PREVIEW_SLOT_HEIGHT: usize = 192;

const PANEL_CHILD_BAR_THICKNESS: usize = 5;

const PANEL_CHILD_HORIZONTAL_TRACK_X_OFFSET: usize = 10;

const PANEL_CHILD_TRACK_EDGE_OFFSET: usize = 12;

const PANEL_CHILD_HORIZONTAL_TRACK_WIDTH_INSET: usize = 24;

const PANEL_CHILD_VERTICAL_TRACK_Y_OFFSET: usize = 8;

const PANEL_CHILD_VERTICAL_TRACK_HEIGHT_INSET: usize = 16;

pub(super) struct CoverageMarkers {
    pub(super) selected_preview_visible: bool,
    pub(super) selected_preview_interaction_visible: bool,
    pub(super) detail_tables_hidden: bool,
    pub(super) scrollbar_thumb_bottom: bool,
    pub(super) contract_rows_fit: bool,
    pub(super) inspector_rows_fit: bool,
    pub(super) tree_view_selected: bool,
    pub(super) tree_view_settings_visible: bool,
    pub(super) tree_view_line_option_visible: bool,
    pub(super) tree_view_node_marker_option_visible: bool,
    pub(super) tree_view_trigger_option_visible: bool,
    pub(super) tree_view_action_logged: bool,
    pub(super) panel_scrollbars_visible: bool,
    pub(super) navigation_collapsed_pixels_changed: usize,
    pub(super) legacy_preview_signatures: usize,
    pub(super) legacy_preview_signature_collisions: usize,
}

fn tree_view_option_visible(tree_view: Option<&StoryExample>, expected: &str) -> bool {
    let screen_state = StorybookScreenState::default();
    let scenario = ScenarioContext {
        selected_page: "tree-view",
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: 0,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: &screen_state,
    };
    tree_view.is_some_and(|example| {
        inspector_rows::settings_rows(example.tree.root(), example, scenario)
            .iter()
            .any(|it| it == expected)
    })
}

fn navigation_collapsed_pixels_changed() -> usize {
    let open = render::render_storybook_canvas_for("dark", DEFAULT_STORYBOOK_PAGE, false);
    let mut collapsed = navigation_tree::TreeExpansionState::default();
    collapsed.toggle(crate::catalog::story_map::StoryGroup::Atoms);
    let closed = render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: "dark",
        selected_page: DEFAULT_STORYBOOK_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: 0,
        preset_tab_scroll_x: 0,
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: panel_scroll_state::PanelScrollOffsets::default(),
        tree_expansion: collapsed,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: StorybookScreenState::default(),
    });
    let diff = pixel_difference(open.pixels(), closed.pixels());
    navigation_diff_above_minimum(diff)
}

fn navigation_diff_above_minimum(diff: usize) -> usize {
    if diff > MIN_NAV_COLLAPSE_DIFF {
        diff
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{MIN_NAV_COLLAPSE_DIFF, navigation_diff_above_minimum};

    #[test]
    fn navigation_diff_requires_more_than_the_minimum_pixel_count() {
        assert_eq!(0, navigation_diff_above_minimum(MIN_NAV_COLLAPSE_DIFF));
        assert_eq!(
            MIN_NAV_COLLAPSE_DIFF + 1,
            navigation_diff_above_minimum(MIN_NAV_COLLAPSE_DIFF + 1)
        );
    }
}

#[path = "coverage_markers/visible_panel_scrollbar.rs"]
mod visible_panel_scrollbar;
pub(super) use visible_panel_scrollbar::build;
use visible_panel_scrollbar::pixel_difference;
