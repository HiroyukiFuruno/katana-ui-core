#[cfg(test)]
use super::{NavigationRow, TreeExpansionState, visible_rows};

use crate::catalog::story_map::{
    STORY_GROUPS, STORY_PATH_GROUPS, StoryGroup, StoryPath, StorySection,
};

use crate::requirements::StoryRequirements;

use crate::visual::layout_metrics;

use crate::visual::navigation_tree::row_from_click;

#[path = "navigation_tree_hierarchy_tests.rs"]
mod navigation_tree_hierarchy_tests;

#[cfg(test)]
#[test]
fn tree_rows_use_hierarchy_labels_without_slash() {
    for group in STORY_GROUPS {
        assert!(
            !group.label().contains('/'),
            "{group:?} has slash-style label"
        );
    }
    for section in StorySection::ALL {
        assert!(
            !section.label().contains('/'),
            "{section:?} has slash-style label"
        );
    }
}

#[cfg(test)]
#[test]
fn tree_rows_model_information_hierarchy_not_directory_file_icons() {
    let rows = visible_rows(TreeExpansionState::default());
    assert!(
        rows.iter()
            .any(|it| matches!(it, NavigationRow::Group(StoryGroup::Data)))
    );
    assert!(rows.iter().any(|it| {
        matches!(
            it,
            NavigationRow::Section {
                group: StoryGroup::Data,
                section: StorySection::Structured
            }
        )
    }));
    assert!(rows.iter().any(|it| {
        matches!(
            it,
            NavigationRow::Page {
                page: "tree-view",
                group: StoryGroup::Data,
                section: StorySection::Structured
            }
        )
    }));
}

#[cfg(test)]
#[test]
fn row_from_click_uses_navigation_hit_rect_boundaries() {
    let expansion = TreeExpansionState::default();
    let x = layout_metrics::NAV_ROW_X + 1;
    let y = layout_metrics::NAV_FIRST_ROW_Y + 1;
    let outside_left_x = layout_metrics::NAV_ROW_X.saturating_sub(1);
    let outside_right_x = layout_metrics::NAV_ROW_X + layout_metrics::NAV_ROW_WIDTH;
    let outside_top_y = layout_metrics::NAV_FIRST_ROW_Y.saturating_sub(1);
    let outside_bottom_y = layout_metrics::NAV_FIRST_ROW_Y + layout_metrics::NAV_ROW_HEIGHT;

    assert_eq!(
        Some(NavigationRow::Group(StoryGroup::Foundation)),
        row_from_click(x, y, expansion)
    );
    assert_eq!(None, row_from_click(outside_left_x, y, expansion));
    assert_eq!(None, row_from_click(outside_right_x, y, expansion));
    assert_eq!(None, row_from_click(x, outside_top_y, expansion));
    assert_eq!(None, row_from_click(x, outside_bottom_y, expansion));
}

#[path = "navigation_tree_tests/section_all_group.rs"]
mod section_all_group;
