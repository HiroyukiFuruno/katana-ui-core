use super::*;

pub(super) fn cell(row: usize, column: usize) -> UiGridCell {
    UiGridCell {
        coordinate: UiGridCoordinate::new(row, column),
        bounds: UiRect::new(0, 0, 10, 10),
        clipped_bounds: UiRect::new(0, 0, 10, 10),
        text: "value".to_string(),
        appearance: Default::default(),
        row_span: 1,
        column_span: 1,
        selected: false,
        active: false,
        frozen_row: row == 0,
        frozen_column: column == 0,
        accessibility_row_index: row.saturating_add(1),
        accessibility_column_index: column.saturating_add(1),
    }
}

pub(super) fn valid_props() -> UiGridProps {
    UiGridProps {
        row_count: 3,
        column_count: 3,
        visible_range: UiGridVisibleRange {
            rows: UiGridIndexRange::new(1, 3),
            columns: UiGridIndexRange::new(1, 3),
            frozen_rows: 1,
            frozen_columns: 1,
        },
        active_cell: Some(UiGridCoordinate::new(1, 1)),
        selection: Some(UiGridSelection::new(
            UiGridCoordinate::new(1, 1),
            UiGridCoordinate::new(2, 2),
        )),
        cells: vec![cell(0, 0), cell(1, 1)],
        ..UiGridProps::default()
    }
}

#[test]
fn valid_grid_props_accept_frozen_and_scrolled_cells() {
    assert_eq!(Ok(()), valid_props().validate());

    let mut without_active_or_selection = valid_props();
    without_active_or_selection.active_cell = None;
    without_active_or_selection.selection = None;
    assert_eq!(Ok(()), without_active_or_selection.validate());
}

#[test]
fn grid_props_reject_invalid_ranges_active_and_selection() {
    let mut range = valid_props();
    range.visible_range.rows = UiGridIndexRange::new(3, 2);
    assert_eq!(
        Err(UiGridValidationError::VisibleRangeOutsideGrid),
        range.validate()
    );

    let mut active = valid_props();
    active.active_cell = Some(UiGridCoordinate::new(3, 0));
    assert_eq!(
        Err(UiGridValidationError::ActiveCellOutsideGrid),
        active.validate()
    );

    let mut selection = valid_props();
    selection.selection = Some(UiGridSelection::new(
        UiGridCoordinate::new(0, 0),
        UiGridCoordinate::new(0, 3),
    ));
    assert_eq!(
        Err(UiGridValidationError::SelectionOutsideGrid),
        selection.validate()
    );
}

#[test]
fn grid_props_reject_invalid_cell_coordinates_and_metadata() {
    let mut outside_grid = valid_props();
    outside_grid.cells = vec![cell(3, 0)];
    assert_eq!(
        Err(UiGridValidationError::CellOutsideGrid),
        outside_grid.validate()
    );

    let mut outside_range = valid_props();
    outside_range.visible_range.rows = UiGridIndexRange::new(2, 3);
    outside_range.visible_range.columns = UiGridIndexRange::new(2, 3);
    outside_range.cells = vec![cell(1, 1)];
    assert_eq!(
        Err(UiGridValidationError::CellOutsideMaterializedRange {
            coordinate: UiGridCoordinate::new(1, 1)
        }),
        outside_range.validate()
    );

    let mut duplicate = valid_props();
    duplicate.cells = vec![cell(1, 1), cell(1, 1)];
    assert_eq!(
        Err(UiGridValidationError::DuplicateCell {
            coordinate: UiGridCoordinate::new(1, 1)
        }),
        duplicate.validate()
    );

    let mut accessibility = valid_props();
    accessibility.cells = vec![UiGridCell {
        accessibility_row_index: 0,
        ..cell(1, 1)
    }];
    assert_eq!(
        Err(UiGridValidationError::AccessibilityIndexMismatch {
            coordinate: UiGridCoordinate::new(1, 1)
        }),
        accessibility.validate()
    );
}

#[test]
fn legacy_grid_cell_json_defaults_appearance_and_spans() -> Result<(), serde_json::Error> {
    let value = serde_json::json!({
        "coordinate": {"row": 1, "column": 2},
        "bounds": {"x": 0, "y": 0, "width": 10, "height": 10},
        "clipped_bounds": {"x": 0, "y": 0, "width": 10, "height": 10},
        "text": "legacy",
        "selected": false,
        "active": false,
        "frozen_row": false,
        "frozen_column": false,
        "accessibility_row_index": 2,
        "accessibility_column_index": 3
    });

    let cell: UiGridCell = serde_json::from_value(value)?;

    assert_eq!(UiGridCell::default().appearance, cell.appearance);
    assert_eq!((1, 1), (cell.row_span, cell.column_span));
    Ok(())
}
