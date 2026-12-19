use super::*;

pub(super) fn missing(message: &'static str) -> std::io::Error {
    std::io::Error::other(message)
}

pub(super) fn large_grid() -> GenericGrid {
    GenericGrid::new("Data", 1_000, 100)
        .row_tracks(GridTrackSizeProvider::fixed(20))
        .column_tracks(GridTrackSizeProvider::fixed(80))
        .viewport(GridViewport::new(320, 100).scroll(160, 200))
        .overscan(1, 1)
        .frozen(1, 1)
}

#[test]
fn large_grid_materializes_only_bounded_visible_coordinates() {
    let grid = large_grid();
    let coordinates = grid.visible_coordinates();

    assert!(coordinates.len() < 100);
    assert!(coordinates.contains(&GridCoordinate::new(0, 0)));
    assert_eq!(
        coordinates.len(),
        coordinates
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
    );
}

#[test]
fn visible_content_becomes_typed_grid_props_with_accessibility_indexes() -> TestResult {
    let base = large_grid();
    let coordinate = base.visible_coordinates()[0];
    let grid = base.with_visible_cells(vec![GridCellContent::new(coordinate, "Header")])?;

    let node = UiNode::from(grid);
    let cell = node
        .props()
        .grid
        .cells
        .iter()
        .find(|cell| cell.coordinate == coordinate)
        .ok_or_else(|| missing("planned coordinate must be rendered"))?;

    assert_eq!(UiNodeKind::Grid, node.kind());
    assert_eq!(1_000, node.props().grid.row_count);
    assert_eq!(100, node.props().grid.column_count);
    assert!(node.props().grid.show_grid_lines);
    assert_eq!("Header", cell.text);
    assert_eq!(coordinate.row + 1, cell.accessibility_row_index);
    assert_eq!(coordinate.column + 1, cell.accessibility_column_index);
    Ok(())
}

#[test]
fn grid_line_visibility_is_preserved_in_typed_render_props() {
    let node = UiNode::from(GenericGrid::new("Grid", 1, 1).show_grid_lines(false));

    assert!(!node.props().grid.show_grid_lines);
}

#[test]
fn merged_cell_span_and_appearance_drive_render_geometry_and_hit_testing() -> TestResult {
    let appearance = GridCellAppearance {
        font_family: "Inter".to_owned(),
        font_size_px: 16,
        bold: true,
        fill_color: Some("#183B66".to_owned()),
        data_bar: Some(GridDataBar {
            positive_color: Some("#63BE7B".to_owned()),
            fill_ratio_basis_points: 7_500,
            show_value: true,
            ..GridDataBar::default()
        }),
        ..GridCellAppearance::default()
    };
    let span = GridCellSpan::new(GridCoordinate::new(0, 0), 1, 3);
    let grid = GenericGrid::new("Grid", 4, 4)
        .row_tracks(GridTrackSizeProvider::fixed(20))
        .column_tracks(GridTrackSizeProvider::fixed(20))
        .viewport(GridViewport::new(80, 80))
        .with_cell_spans(vec![span])?
        .with_visible_cells(vec![
            GridCellContent::new(span.anchor, "Merged").appearance(appearance.clone()),
        ])?;

    assert!(
        !grid
            .visible_coordinates()
            .contains(&GridCoordinate::new(0, 1))
    );
    assert_eq!(
        span.anchor,
        grid.hit_test(45, 10)
            .ok_or_else(|| missing("span must hit"))?
            .coordinate
    );
    let node = UiNode::from(grid);
    let cell = &node.props().grid.cells[0];
    assert_eq!((60, 20), (cell.bounds.width, cell.bounds.height));
    assert_eq!((1, 3), (cell.row_span, cell.column_span));
    assert_eq!(appearance, cell.appearance);
    Ok(())
}

#[test]
fn content_outside_materialized_ranges_is_rejected() {
    let result = large_grid().with_visible_cells(vec![GridCellContent::new(
        GridCoordinate::new(999, 99),
        "outside",
    )]);

    assert!(matches!(
        result,
        Err(UiGridValidationError::CellOutsideMaterializedRange {
            coordinate: GridCoordinate {
                row: 999,
                column: 99
            }
        })
    ));
}

#[test]
fn content_outside_grid_dimensions_is_rejected() {
    assert_eq!(
        Err(UiGridValidationError::CellOutsideGrid),
        large_grid().with_visible_cells(vec![GridCellContent::new(
            GridCoordinate::new(1_000, 0),
            "outside-grid",
        )])
    );
}

#[test]
fn duplicate_visible_content_is_rejected() {
    let base = large_grid();
    let coordinate = base.visible_coordinates()[0];
    let result = base.with_visible_cells(vec![
        GridCellContent::new(coordinate, "first"),
        GridCellContent::new(coordinate, "second"),
    ]);

    assert_eq!(
        Err(UiGridValidationError::DuplicateCell { coordinate }),
        result
    );
}
