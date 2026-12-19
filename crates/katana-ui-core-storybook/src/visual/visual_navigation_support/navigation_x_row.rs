use super::*;

pub(in super::super) fn navigation_sample_rows(
    expansion: TreeExpansionState,
) -> Option<[(usize, usize); NAV_SAMPLE_ROW_COUNT]> {
    Some([
        (
            NAV_DEPTH_GROUP,
            navigation_row_y_for_group(expansion, StoryGroup::Foundation)?,
        ),
        (NAV_DEPTH_SECTION, navigation_row_y_for_section(expansion)?),
        (
            NAV_DEPTH_PAGE,
            navigation_row_y_for_section_page(expansion)?,
        ),
    ])
}

pub(in super::super) fn navigation_expandable_sample_rows(
    expansion: TreeExpansionState,
) -> Option<[(usize, usize); NAV_EXPANDABLE_SAMPLE_ROW_COUNT]> {
    Some([
        (
            NAV_DEPTH_GROUP,
            navigation_row_y_for_group(expansion, StoryGroup::Foundation)?,
        ),
        (NAV_DEPTH_SECTION, navigation_row_y_for_section(expansion)?),
    ])
}

pub(in super::super) fn navigation_line_x(depth: usize) -> usize {
    match depth {
        NAV_DEPTH_GROUP => NAV_GROUP_LINE_X,
        NAV_DEPTH_SECTION => NAV_SECTION_LINE_X,
        NAV_DEPTH_PAGE => NAV_PAGE_LINE_X,
        _ => NAV_PAGE_LINE_X,
    }
}

pub(in super::super) fn navigation_row_y_for_group(
    expansion: TreeExpansionState,
    group: StoryGroup,
) -> Option<usize> {
    visible_rows(expansion)
        .iter()
        .position(|row| matches!(row, NavigationRow::Group(found_group) if *found_group == group))
        .map(|index| layout_metrics::NAV_FIRST_ROW_Y + index * layout_metrics::NAV_ROW_STEP)
}

pub(in super::super) fn navigation_row_y_for_section(
    expansion: TreeExpansionState,
) -> Option<usize> {
    visible_rows(expansion)
        .iter()
        .position(|row| matches!(row, NavigationRow::Section { .. }))
        .map(|index| layout_metrics::NAV_FIRST_ROW_Y + index * layout_metrics::NAV_ROW_STEP)
}

pub(in super::super) fn navigation_row_y_for_section_page(
    expansion: TreeExpansionState,
) -> Option<usize> {
    visible_rows(expansion)
        .iter()
        .position(|row| matches!(row, NavigationRow::Page { .. }))
        .map(|index| layout_metrics::NAV_FIRST_ROW_Y + index * layout_metrics::NAV_ROW_STEP)
}

pub(in super::super) fn navigation_next_page_row_y_after_page(
    expansion: TreeExpansionState,
    page: &str,
) -> Option<usize> {
    let rows = visible_rows(expansion);
    let current = rows.iter().position(|row| {
        matches!(
            row,
            NavigationRow::Page { page: row_page, .. }
                | NavigationRow::PageWithoutSection { page: row_page, .. }
                if *row_page == page
        )
    })?;
    rows.iter()
        .enumerate()
        .skip(current + 1)
        .find(|(_, row)| is_page_row(row))
        .map(|(index, _)| layout_metrics::NAV_FIRST_ROW_Y + index * layout_metrics::NAV_ROW_STEP)
}

pub(super) fn is_page_row(row: &NavigationRow) -> bool {
    matches!(
        row,
        NavigationRow::Page { .. } | NavigationRow::PageWithoutSection { .. }
    )
}

pub(in super::super) fn navigation_row_y_and_depth_for_page(
    expansion: TreeExpansionState,
    page: &str,
) -> Option<(usize, usize)> {
    visible_rows(expansion)
        .iter()
        .enumerate()
        .find_map(|(index, row)| {
            let depth = match row {
                NavigationRow::Page { page: row_page, .. } if *row_page == page => NAV_DEPTH_PAGE,
                NavigationRow::PageWithoutSection { page: row_page, .. } if *row_page == page => {
                    NAV_DEPTH_SECTION
                }
                _ => return None,
            };
            Some((
                layout_metrics::NAV_FIRST_ROW_Y + index * layout_metrics::NAV_ROW_STEP,
                depth,
            ))
        })
}

pub(in super::super) fn navigation_label_x(depth: usize) -> usize {
    match depth {
        NAV_DEPTH_GROUP => NAV_GROUP_LABEL_X,
        NAV_DEPTH_SECTION => NAV_SECTION_LABEL_X,
        NAV_DEPTH_PAGE => NAV_PAGE_LABEL_X,
        _ => NAV_PAGE_LABEL_X,
    }
}

pub(in super::super) fn navigation_connector_target_x(depth: usize) -> usize {
    navigation_label_x(depth).saturating_sub(1)
}

pub(in super::super) fn navigation_text_connector_sample_x(depth: usize) -> usize {
    navigation_label_x(depth).saturating_sub(2)
}

pub(in super::super) fn navigation_horizontal_connector_sample_x(depth: usize) -> usize {
    navigation_line_x(depth) + 1
}

pub(in super::super) fn navigation_label_sample_width(depth: usize) -> usize {
    match depth {
        NAV_DEPTH_GROUP => NAV_GROUP_LABEL_SAMPLE_WIDTH,
        NAV_DEPTH_SECTION => NAV_SECTION_LABEL_SAMPLE_WIDTH,
        NAV_DEPTH_PAGE => NAV_PAGE_LABEL_SAMPLE_WIDTH,
        _ => NAV_PAGE_LABEL_SAMPLE_WIDTH,
    }
}

pub(in super::super) fn navigation_disclosure_center_x(depth: usize) -> usize {
    navigation_disclosure_left_x(depth) + navigation_disclosure_center_offset()
}

pub(super) fn navigation_disclosure_left_x(depth: usize) -> usize {
    navigation_line_x(depth).saturating_sub(NAV_DISCLOSURE_INSET)
}

pub(super) fn navigation_disclosure_center_offset() -> usize {
    navigation_disclosure_size() / 2
}

pub(super) fn navigation_disclosure_size() -> usize {
    NAV_DISCLOSURE_SIZE
}
