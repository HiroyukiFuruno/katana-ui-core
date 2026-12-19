use katana_ui_core::molecule::{
    GenericGrid, GridAction, GridCellAppearance, GridCellContent, GridCellSpan, GridCoordinate,
    GridDataBar, GridNavigationIntent, GridTrackSizeProvider, GridViewport,
};

use katana_ui_core::render_model::{UiGridValidationError, UiNode, UiNodeKind};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn keyboard_navigation_clamps_and_preserves_extended_anchor() -> TestResult {
    let mut grid = GenericGrid::new("Grid", 10, 10).active_cell(GridCoordinate::new(5, 5));

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Right,
        extend: false,
    });
    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Up,
        extend: true,
    });

    let selection = grid
        .selection()
        .ok_or_else(|| missing("selection must exist"))?;
    assert_eq!(GridCoordinate::new(5, 6), selection.anchor);
    assert_eq!(GridCoordinate::new(4, 6), selection.active);
    assert_eq!(GridCoordinate::new(4, 6), selection.start);
    assert_eq!(GridCoordinate::new(5, 6), selection.end);

    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::Home,
        extend: false,
    });
    assert_eq!(Some(GridCoordinate::new(4, 0)), grid.active_coordinate());
    Ok(())
}

#[test]
fn hit_test_uses_rendered_half_open_bounds_and_frozen_geometry() -> TestResult {
    let grid = GenericGrid::new("Grid", 4, 4)
        .row_tracks(GridTrackSizeProvider::fixed(20))
        .column_tracks(GridTrackSizeProvider::fixed(20))
        .viewport(GridViewport::new(60, 60).scroll(20, 20))
        .frozen(1, 1);

    let frozen = grid
        .hit_test(0, 0)
        .ok_or_else(|| missing("frozen corner must hit"))?;
    let adjacent = grid
        .hit_test(20, 20)
        .ok_or_else(|| missing("left/top edge must hit"))?;

    assert_eq!(GridCoordinate::new(0, 0), frozen.coordinate);
    assert!(frozen.frozen_row);
    assert!(frozen.frozen_column);
    assert_eq!(GridCoordinate::new(2, 2), adjacent.coordinate);
    assert_eq!(None, grid.hit_test(60, 60));
    assert_eq!(
        None,
        GenericGrid::new("Zero", 1, 1)
            .viewport(GridViewport::new(0, 0))
            .hit_test(0, 0)
    );
    Ok(())
}

#[path = "generic_grid_component_contract/grid_content_visible.rs"]
mod grid_content_visible;
use grid_content_visible::{large_grid, missing};

#[path = "generic_grid_component_contract/span_navigation_anchor.rs"]
mod span_navigation_anchor;

#[path = "generic_grid_component_contract/grid_node_props.rs"]
mod grid_node_props;
