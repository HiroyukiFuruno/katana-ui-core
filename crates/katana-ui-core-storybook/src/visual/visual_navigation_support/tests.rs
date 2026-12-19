use super::*;
use crate::test_assert::KucTestExpect;

#[test]
fn navigation_helpers_cover_missing_sectioned_and_unsectioned_pages() {
    let expansion = TreeExpansionState::default();
    let rows = visible_rows(expansion);
    let (sectioned, unsectioned) = first_page_kinds(&rows);

    assert_eq!(
        Some(NAV_DEPTH_PAGE),
        navigation_row_y_and_depth_for_page(expansion, sectioned).map(|(_, depth)| depth)
    );
    assert_eq!(
        Some(NAV_DEPTH_SECTION),
        navigation_row_y_and_depth_for_page(expansion, unsectioned).map(|(_, depth)| depth)
    );
    assert_eq!(
        None,
        navigation_row_y_and_depth_for_page(expansion, "missing-page")
    );
    assert!(
        navigation_next_page_row_y_after_page(expansion, sectioned).is_some(),
        "the first sectioned page should have a following page"
    );
    assert_eq!(
        None,
        navigation_next_page_row_y_after_page(expansion, "missing-page")
    );
    assert!(
        rows.iter().any(|row| !is_page_row(row)),
        "navigation rows should include non-page hierarchy entries"
    );

    assert_eq!(NAV_PAGE_LINE_X, navigation_line_x(usize::MAX));
    assert_eq!(NAV_PAGE_LABEL_X, navigation_label_x(usize::MAX));
    assert_eq!(
        NAV_PAGE_LABEL_SAMPLE_WIDTH,
        navigation_label_sample_width(NAV_DEPTH_PAGE)
    );
    assert_eq!(
        NAV_PAGE_LABEL_SAMPLE_WIDTH,
        navigation_label_sample_width(usize::MAX)
    );
}

fn first_page_kinds(rows: &[NavigationRow]) -> (&'static str, &'static str) {
    let sectioned = rows
        .iter()
        .find_map(|row| match row {
            NavigationRow::Page { page, .. } => Some(*page),
            _ => None,
        })
        .kuc_expect("default navigation should contain a sectioned page");
    let unsectioned = rows
        .iter()
        .find_map(|row| match row {
            NavigationRow::PageWithoutSection { page, .. } => Some(*page),
            _ => None,
        })
        .kuc_expect("default navigation should contain an unsectioned page");
    (sectioned, unsectioned)
}
