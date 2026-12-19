use super::*;

#[test]
fn ui_node_uses_effective_scroll_offsets_in_grid_and_interaction_props() {
    let node = UiNode::from(
        GenericGrid::new("Grid", 2, 2)
            .row_tracks(GridTrackSizeProvider::fixed(10))
            .column_tracks(GridTrackSizeProvider::fixed(10))
            .viewport(GridViewport::new(10, 10).scroll(u32::MAX, u32::MAX)),
    );

    assert_eq!(10, node.props().grid.viewport.scroll_x);
    assert_eq!(10, node.props().grid.viewport.scroll_y);
    assert_eq!("10,10", node.props().interaction.value);
}

#[test]
fn empty_grid_never_creates_selection_or_active_cell() {
    let mut grid = GenericGrid::new("Empty", 0, 10).active_cell(GridCoordinate::new(4, 4));

    grid.apply_action(GridAction::Select {
        coordinate: GridCoordinate::new(1, 1),
        extend: true,
    });
    grid.apply_action(GridAction::Navigate {
        intent: GridNavigationIntent::PageDown,
        extend: false,
    });

    assert_eq!(None, grid.active_coordinate());
    assert_eq!(None, grid.selection());
    assert!(grid.visible_coordinates().is_empty());
}

#[test]
fn all_grid_actions_emit_typed_clamped_state_transitions() {
    let mut grid = GenericGrid::new("Grid", 10, 10)
        .row_tracks(GridTrackSizeProvider::fixed(20))
        .column_tracks(GridTrackSizeProvider::fixed(20))
        .viewport(GridViewport::new(40, 40))
        .active_cell(GridCoordinate::new(5, 5));

    assert!(grid.state_id().as_str().starts_with("state:Grid:"));
    for intent in [
        GridNavigationIntent::Left,
        GridNavigationIntent::Down,
        GridNavigationIntent::End,
        GridNavigationIntent::PageUp,
        GridNavigationIntent::PageDown,
    ] {
        grid.apply_action(GridAction::Navigate {
            intent,
            extend: false,
        });
    }
    grid.apply_action(GridAction::Select {
        coordinate: GridCoordinate::new(usize::MAX, usize::MAX),
        extend: true,
    });
    assert_eq!(Some(GridCoordinate::new(9, 9)), grid.active_coordinate());

    let scrolled = grid.apply_action(GridAction::ScrollTo { x: 40, y: 60 });
    assert_eq!(
        katana_ui_core::molecule::GridEvent::Scrolled(GridViewport::new(40, 40).scroll(40, 60)),
        scrolled
    );
    assert_eq!(
        katana_ui_core::molecule::GridEvent::None,
        grid.apply_action(GridAction::ScrollTo { x: 40, y: 60 })
    );
    assert_eq!(
        katana_ui_core::molecule::GridEvent::SelectionChanged(None),
        grid.apply_action(GridAction::ClearSelection)
    );
    assert_eq!(
        &katana_ui_core::molecule::GridEvent::SelectionChanged(None),
        grid.last_event()
    );
}

#[test]
fn extreme_track_geometry_clamps_signed_bounds_without_overflow() {
    let positive_grid = GenericGrid::new("Positive", 2, 2)
        .row_tracks(GridTrackSizeProvider::variable(vec![u32::MAX, 1], 1))
        .column_tracks(GridTrackSizeProvider::variable(vec![u32::MAX, 1], 1))
        .viewport(GridViewport::new(u32::MAX, u32::MAX))
        .frozen(2, 2);
    let positive = positive_grid.layout();
    let negative = GenericGrid::new("Negative", 2, 2)
        .row_tracks(GridTrackSizeProvider::variable(vec![u32::MAX, 1], 1))
        .column_tracks(GridTrackSizeProvider::variable(vec![u32::MAX, 1], 1))
        .viewport(GridViewport::new(100, 100).scroll(u32::MAX, u32::MAX))
        .overscan(1, 1)
        .layout();

    assert!(positive.cells.iter().any(|cell| cell.bounds.x == i32::MAX));
    assert!(positive.cells.iter().any(|cell| cell.bounds.y == i32::MAX));
    assert!(negative.cells.iter().any(|cell| cell.bounds.x == i32::MIN));
    assert!(negative.cells.iter().any(|cell| cell.bounds.y == i32::MIN));
    assert_eq!(
        Some(GridCoordinate::new(1, 1)),
        positive_grid
            .hit_test(i32::MAX, i32::MAX)
            .map(|hit| hit.coordinate)
    );
}

#[test]
fn serialized_ui_node_without_grid_props_uses_backward_compatible_default() -> TestResult {
    let node = UiNode::from(GenericGrid::new("Grid", 2, 2));
    let mut value = serde_json::to_value(node)?;
    value["props"]
        .as_object_mut()
        .ok_or_else(|| missing("props must be an object"))?
        .remove("grid");

    let decoded: UiNode = serde_json::from_value(value)?;

    assert_eq!(UiNodeKind::Grid, decoded.kind());
    assert_eq!(0, decoded.props().grid.row_count);
    assert!(decoded.props().grid.cells.is_empty());
    Ok(())
}

#[test]
fn generic_grid_and_layout_serde_round_trip_keeps_public_state() -> TestResult {
    let grid = large_grid().active_cell(GridCoordinate::new(10, 2));
    let encoded_grid = serde_json::to_string(&grid)?;
    let decoded_grid: GenericGrid = serde_json::from_str(&encoded_grid)?;
    let layout = decoded_grid.layout();
    let encoded_layout = serde_json::to_string(&layout)?;
    let decoded_layout: katana_ui_core::molecule::GridLayout =
        serde_json::from_str(&encoded_layout)?;

    assert_eq!(
        grid.visible_coordinates(),
        decoded_grid.visible_coordinates()
    );
    assert_eq!(layout, decoded_layout);
    assert_eq!(grid.selection(), decoded_grid.selection());

    let selected_node = UiNode::from(decoded_grid);
    assert!(
        selected_node
            .props()
            .grid
            .cells
            .iter()
            .any(|cell| cell.selected)
    );

    let owned_label = GenericGrid::new("Owned", 1, 1)
        .viewport(GridViewport::new(1, 1))
        .with_visible_cells(Vec::<GridCellContent>::new())?;
    assert_eq!(1, owned_label.visible_coordinates().len());
    Ok(())
}
