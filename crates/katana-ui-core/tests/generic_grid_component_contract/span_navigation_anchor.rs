use super::*;

#[test]
fn legacy_generic_grid_defaults_to_visible_grid_lines() -> TestResult {
    let mut value = serde_json::to_value(GenericGrid::new("Legacy", 1, 1).show_grid_lines(false))?;
    let removed = value
        .as_object_mut()
        .and_then(|object| object.remove("show_grid_lines"));
    assert_eq!(Some(serde_json::Value::Bool(false)), removed);

    let grid: GenericGrid = serde_json::from_value(value)?;
    let node = UiNode::from(grid);

    assert!(node.props().grid.show_grid_lines);
    Ok(())
}

#[test]
fn cell_span_validation_rejects_invalid_overlap_and_frozen_crossing() {
    let anchor = GridCoordinate::new(0, 0);
    let invalid = GridCellSpan::new(anchor, 0, 1);
    let outside = GridCellSpan::new(GridCoordinate::new(3, 3), 2, 1);
    let first = GridCellSpan::new(anchor, 2, 2);
    let second = GridCellSpan::new(GridCoordinate::new(1, 1), 2, 2);
    let crossing = GridCellSpan::new(anchor, 2, 1);

    assert_eq!(
        Err(UiGridValidationError::InvalidCellSpan { anchor }),
        GenericGrid::new("Grid", 4, 4).with_cell_spans(vec![invalid])
    );
    assert_eq!(
        Err(UiGridValidationError::InvalidCellSpan {
            anchor: outside.anchor
        }),
        GenericGrid::new("Grid", 4, 4).with_cell_spans(vec![outside])
    );
    assert_eq!(
        Err(UiGridValidationError::OverlappingCellSpans {
            first: first.anchor,
            second: second.anchor,
        }),
        GenericGrid::new("Grid", 4, 4).with_cell_spans(vec![first, second])
    );
    assert_eq!(
        Err(UiGridValidationError::CellSpanCrossesFrozenBoundary { anchor }),
        GenericGrid::new("Grid", 4, 4)
            .frozen(1, 0)
            .with_cell_spans(vec![crossing])
    );
}

#[test]
fn selecting_a_coordinate_covered_by_a_span_selects_its_anchor() -> TestResult {
    let span = GridCellSpan::new(GridCoordinate::new(1, 1), 2, 2);
    let mut grid = GenericGrid::new("Grid", 4, 4).with_cell_spans(vec![span])?;

    grid.apply_action(GridAction::Select {
        coordinate: GridCoordinate::new(2, 2),
        extend: false,
    });

    assert_eq!(Some(span.anchor), grid.active_coordinate());
    Ok(())
}

#[test]
fn navigation_skips_covered_span_coordinates_in_each_forward_direction() -> TestResult {
    let horizontal = GridCellSpan::new(GridCoordinate::new(1, 1), 1, 2);
    let vertical = GridCellSpan::new(GridCoordinate::new(2, 3), 2, 1);
    let mut grid = GenericGrid::new("Grid", 6, 6)
        .with_cell_spans(vec![horizontal, vertical])?
        .active_cell(horizontal.anchor);

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Right,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(1, 3)), grid.active_coordinate());

    grid.apply_action(GridAction::Select {
        coordinate: vertical.anchor,
        extend: false,
    });
    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Down,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(4, 3)), grid.active_coordinate());
    Ok(())
}

#[test]
fn adding_spans_normalizes_existing_selection_to_span_anchor() -> TestResult {
    let span = GridCellSpan::new(GridCoordinate::new(1, 1), 2, 2);
    let grid = GenericGrid::new("Grid", 4, 4)
        .active_cell(GridCoordinate::new(2, 2))
        .with_cell_spans(vec![span])?;

    assert_eq!(Some(span.anchor), grid.active_coordinate());
    assert_eq!(
        Some(span.anchor),
        grid.selection().map(|selection| selection.anchor)
    );
    Ok(())
}

#[test]
fn navigation_handles_candidates_outside_and_clamped_inside_current_span() -> TestResult {
    let middle_span = GridCellSpan::new(GridCoordinate::new(1, 1), 1, 2);
    let mut outside = GenericGrid::new("Grid", 4, 4)
        .with_cell_spans(vec![middle_span])?
        .active_cell(middle_span.anchor);
    outside.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::End,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(1, 3)), outside.active_coordinate());

    let leading_span = GridCellSpan::new(GridCoordinate::new(0, 0), 1, 2);
    let mut clamped = GenericGrid::new("Grid", 4, 4)
        .with_cell_spans(vec![leading_span])?
        .active_cell(leading_span.anchor);
    clamped.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Left,
        extend: false,
    });
    assert_eq!(Some(leading_span.anchor), clamped.active_coordinate());
    Ok(())
}

#[test]
fn navigation_skips_hidden_rows_and_columns() {
    let tracks = GridTrackSizeProvider::variable_with_hidden(vec![10, 10, 10, 10], 10, vec![1, 2]);
    let mut grid = GenericGrid::new("Grid", 4, 4)
        .row_tracks(tracks.clone())
        .column_tracks(tracks)
        .active_cell(GridCoordinate::new(0, 0));

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Right,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(0, 3)), grid.active_coordinate());

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Down,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(3, 3)), grid.active_coordinate());

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Home,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(3, 0)), grid.active_coordinate());
}
