use super::{NavigationRow, TreeExpansionState, visible_rows};
use crate::catalog::story_map::{STORY_GROUPS, StoryGroup, StorySection};

const HIERARCHY_WINDOW_SIZE: usize = 3;

#[test]
fn tree_rows_include_groups_and_sections() {
    let rows = visible_rows(TreeExpansionState::default());
    assert_groups_present(&rows);
    assert_required_sections_present(&rows);
    assert_two_level_hierarchy_present(&rows);
}

fn assert_groups_present(rows: &[NavigationRow]) {
    for group in STORY_GROUPS {
        assert!(rows.iter().any(|row| {
            matches!(row, NavigationRow::Group(found_group) if *found_group == *group)
        }));
    }
}

fn assert_required_sections_present(rows: &[NavigationRow]) {
    let forms_section = StorySection::Selection;
    assert!(rows.iter().any(|row| {
        matches!(row, NavigationRow::Section { group: StoryGroup::Forms, section: found_section } if *found_section == forms_section)
    }));
    assert_page_in_section(
        rows,
        "select-box",
        StoryGroup::Forms,
        StorySection::Selection,
    );
    assert_page_in_section(
        rows,
        "theme-tokens",
        StoryGroup::Foundation,
        StorySection::Theme,
    );
}

fn assert_page_in_section(
    rows: &[NavigationRow],
    page: &str,
    group: StoryGroup,
    section: StorySection,
) {
    assert!(rows.iter().any(|row| {
        matches!(row, NavigationRow::Page { page: found_page, group: found_group, section: found_section } if *found_page == page && *found_group == group && *found_section == section)
    }));
}

fn assert_two_level_hierarchy_present(rows: &[NavigationRow]) {
    let rows_str = rows
        .iter()
        .map(|row| match row {
            NavigationRow::Group { .. } => "group",
            NavigationRow::Section { .. } => "section",
            NavigationRow::Page { .. } => "page",
            NavigationRow::PageWithoutSection { .. } => "page-without-section",
        })
        .collect::<Vec<_>>();
    assert!(
        rows_str
            .windows(HIERARCHY_WINDOW_SIZE)
            .any(|it| it[0] == "group" && it[1] == "section" && it[2] == "page")
    );
}
