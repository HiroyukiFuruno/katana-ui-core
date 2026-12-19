use katana_ui_core::render_model::{
    UiGridCell, UiGridCoordinate, UiGridIndexRange, UiGridProps, UiGridSelection,
    UiGridValidationError, UiGridVisibleRange, UiRect,
};

#[test]
fn grid_range_and_selection_helpers_keep_half_open_and_inclusive_semantics() {
    let range = UiGridIndexRange::new(2, 5);
    let empty = UiGridIndexRange::new(4, 4);
    let forward = UiGridSelection::new(UiGridCoordinate::new(3, 1), UiGridCoordinate::new(1, 4));
    let reverse = UiGridSelection::new(UiGridCoordinate::new(1, 4), UiGridCoordinate::new(3, 1));

    assert!(range.contains(2));
    assert!(!range.contains(5));
    assert_eq!(3, range.len());
    assert!(!range.is_empty());
    assert!(empty.is_empty());
    assert_eq!(UiGridCoordinate::new(1, 1), forward.start);
    assert_eq!(UiGridCoordinate::new(3, 4), forward.end);
    assert_eq!(forward.start, reverse.start);
    assert_eq!(forward.end, reverse.end);
    assert!(forward.contains(UiGridCoordinate::new(2, 3)));
    assert!(!forward.contains(UiGridCoordinate::new(0, 3)));
}

#[test]
fn grid_props_reject_invalid_overlapping_and_frozen_crossing_spans() {
    let mut invalid = valid_props();
    invalid.cells = vec![UiGridCell {
        row_span: 0,
        ..cell(1, 1)
    }];
    assert_eq!(
        Err(UiGridValidationError::InvalidCellSpan {
            anchor: UiGridCoordinate::new(1, 1)
        }),
        invalid.validate()
    );

    let mut overlapping = valid_props();
    overlapping.cells = vec![
        UiGridCell {
            row_span: 2,
            column_span: 2,
            ..cell(1, 1)
        },
        cell(2, 2),
    ];
    assert_eq!(
        Err(UiGridValidationError::OverlappingCellSpans {
            first: UiGridCoordinate::new(1, 1),
            second: UiGridCoordinate::new(2, 2),
        }),
        overlapping.validate()
    );

    let mut crossing = valid_props();
    crossing.cells = vec![UiGridCell {
        coordinate: UiGridCoordinate::new(0, 1),
        row_span: 2,
        accessibility_row_index: 1,
        accessibility_column_index: 2,
        ..cell(0, 1)
    }];
    assert_eq!(
        Err(UiGridValidationError::CellSpanCrossesFrozenBoundary {
            anchor: UiGridCoordinate::new(0, 1)
        }),
        crossing.validate()
    );
}

#[test]
fn legacy_grid_props_default_to_visible_grid_lines() -> Result<(), serde_json::Error> {
    let value = serde_json::json!({
        "row_count": 0,
        "column_count": 0,
        "total_width": 0,
        "total_height": 0,
        "viewport": {"width": 0, "height": 0, "scroll_x": 0, "scroll_y": 0},
        "visible_range": {
            "rows": {"start": 0, "end": 0},
            "columns": {"start": 0, "end": 0},
            "frozen_rows": 0,
            "frozen_columns": 0
        },
        "selection": null,
        "active_cell": null,
        "cells": []
    });

    let props: UiGridProps = serde_json::from_value(value)?;

    assert!(props.show_grid_lines);
    Ok(())
}

#[test]
fn grid_validation_errors_explain_each_typed_failure() {
    let coordinate = UiGridCoordinate::new(2, 4);
    let errors = [
        UiGridValidationError::VisibleRangeOutsideGrid,
        UiGridValidationError::ActiveCellOutsideGrid,
        UiGridValidationError::SelectionOutsideGrid,
        UiGridValidationError::CellOutsideGrid,
        UiGridValidationError::CellOutsideMaterializedRange { coordinate },
        UiGridValidationError::DuplicateCell { coordinate },
        UiGridValidationError::AccessibilityIndexMismatch { coordinate },
        UiGridValidationError::InvalidCellSpan { anchor: coordinate },
        UiGridValidationError::OverlappingCellSpans {
            first: coordinate,
            second: UiGridCoordinate::new(3, 5),
        },
        UiGridValidationError::CellSpanCrossesFrozenBoundary { anchor: coordinate },
    ];

    for error in errors {
        assert!(!error.to_string().is_empty());
    }
}

#[path = "generic_grid_render_contract/props_grid_cell.rs"]
mod props_grid_cell;
use props_grid_cell::{cell, valid_props};
