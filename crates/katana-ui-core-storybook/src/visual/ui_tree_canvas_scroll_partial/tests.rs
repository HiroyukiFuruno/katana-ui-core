const SOURCE_HEIGHT: usize = 30;
const RASTER_SCALE: f32 = 1.25;
const TEXT_ORIGIN_X: usize = 4;
const EXPECTED_WIDTH: usize = 96;
const EXPECTED_HEIGHT: usize = 48;
use super::*;

use katana_ui_core::atom::Text;

use katana_ui_core::render_model::{UiDimension, UiPosition, UiScrollAreaProps, UiVisualRole};

use katana_ui_core::theme::ThemeSnapshot;

fn render_nested_scroll_source(
    renderer: &UiTreeCanvasRenderer,
    outer: &UiNode,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    source_y: f32,
    target_phase_x: usize,
    target_phase_y: f64,
) -> Canvas {
    let mut source = Canvas::new_scaled_with_logical_phase(
        area.width,
        SOURCE_HEIGHT,
        RASTER_SCALE,
        target_phase_x.saturating_add(area.x),
        target_phase_y + area.y as f64 - f64::from(source_y),
        palette.background,
    );
    let mut source_y_cursor = 0;
    renderer.render_node(
        &mut source,
        outer,
        TEXT_ORIGIN_X,
        &mut source_y_cursor,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area.width,
            height: SOURCE_HEIGHT,
            scroll_y: 0.0,
        },
        palette,
    );
    source
}

fn render_expected_nested_crop(
    source: &Canvas,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    source_y: f32,
    target_phase_x: usize,
    target_phase_y: f64,
) -> Canvas {
    let mut expected = Canvas::new_scaled_with_logical_phase(
        EXPECTED_WIDTH,
        EXPECTED_HEIGHT,
        RASTER_SCALE,
        target_phase_x,
        target_phase_y,
        palette.background,
    );
    let dest_x = expected.to_physical_x(area.x);
    let dest_y = expected.to_physical_y(area.y);
    expected.blit_canvas_physical(
        source,
        PhysicalCanvasBlitRequest {
            dest_x,
            dest_y,
            dest_logical_x: area.x,
            dest_logical_y: area.y,
            width: expected.to_physical_x(area.x.saturating_add(area.width)) - dest_x,
            height: expected.to_physical_y(area.y.saturating_add(area.height)) - dest_y,
            source_y: source.fractional_to_physical_y(source_y),
            source_logical_y: source_y,
        },
    );
    expected
}

fn assert_nested_text_run_bounds(expected: &Canvas, partial: &Canvas) {
    let expected_run = nested_text_run(expected, "full crop");
    let partial_run = nested_text_run(partial, "partial crop");
    assert_eq!(
        (
            expected_run.x(),
            expected_run.y(),
            expected_run.width(),
            expected_run.height()
        ),
        (
            partial_run.x(),
            partial_run.y(),
            partial_run.width(),
            partial_run.height()
        ),
        "nested partial scroll must retain the logical text-run hit bounds"
    );
}

fn assert_nested_text_selection_metadata(expected: &Canvas, partial: &Canvas) {
    let expected_run = nested_text_run(expected, "full crop");
    let partial_run = nested_text_run(partial, "partial crop");
    assert_eq!(
        expected.copy_text_in_selection(
            Some((expected_run.x(), expected_run.y())),
            Some((expected_run.right(), expected_run.bottom())),
        ),
        partial.copy_text_in_selection(
            Some((partial_run.x(), partial_run.y())),
            Some((partial_run.right(), partial_run.bottom())),
        ),
        "nested partial scroll must retain text selection hit metadata"
    );
}

#[path = "tests/nested_crop_partial.rs"]
mod nested_crop_partial;
use nested_crop_partial::nested_text_run;

#[path = "tests/partial_hover_covers.rs"]
mod partial_hover_covers;
use partial_hover_covers::{assert_nested_partial_matches_expected, render_context};
