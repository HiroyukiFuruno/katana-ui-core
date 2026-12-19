use super::*;

use katana_ui_core::atom::Text;

use katana_ui_core::render_model::UiPosition;

use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn scale_two_partial_text_keeps_selection_runs_in_logical_coordinates() {
    let (renderer, palette, area) = render_context();
    let mut canvas = Canvas::new_scaled(96, 48, 2.0, palette.background);
    let text: UiNode = Text::new("selectable partial text").into();

    draw_partially_visible_node(&renderer, &mut canvas, &text, 8, 24, 0.0, area, palette);

    let run = canvas
        .text_runs()
        .iter()
        .find(|run| run.text() == "selectable partial text")
        .expect("partial text must remain selectable after the physical pixel blit");
    assert_eq!(8, run.x());
    assert_eq!(3, run.y());
    assert_eq!(
        Some("selectable partial text".to_string()),
        canvas.copy_text_in_selection(
            Some((run.x(), run.y() + run.height() / 2)),
            Some((run.right(), run.y() + run.height() / 2)),
        )
    );
}

fn render_full_nested_partial_node(
    renderer: &UiTreeCanvasRenderer,
    node: &UiNode,
    parent: &Canvas,
    area: UiTreeRenderArea,
    palette: UiTreeCanvasPalette,
    source_y: f32,
) -> Canvas {
    let mut full = Canvas::new_scaled_with_logical_phase(
        area.width,
        VIEWPORT_HEIGHT,
        SCALE,
        parent.logical_phase_x().saturating_add(area.x),
        parent.effective_logical_phase_y() + area.y as f64 - f64::from(source_y),
        palette.background,
    );
    let mut full_y = 0;
    renderer.render_node(
        &mut full,
        node,
        SCROLL_ROWS,
        &mut full_y,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: area.width,
            height: VIEWPORT_HEIGHT,
            scroll_y: 0.0,
        },
        palette,
    );
    full
}

fn assert_nested_partial_crop(
    full: &Canvas,
    parent: &Canvas,
    area: UiTreeRenderArea,
    source_y: f32,
) {
    let source_physical_y = full.fractional_to_physical_y(source_y);
    let dest_x = parent.to_physical_x(area.x);
    let dest_y = parent.to_physical_y(area.y);
    let copy_width = full.width().min(parent.width().saturating_sub(dest_x));
    let copy_height = full
        .height()
        .saturating_sub(source_physical_y)
        .min(parent.height().saturating_sub(dest_y));
    for y in 0..copy_height {
        for x in 0..copy_width {
            assert_eq!(
                full.pixels()[(source_physical_y + y) * full.width() + x],
                parent.pixels()[(dest_y + y) * parent.width() + dest_x + x],
                "nested partial differs from full crop at x={x}, y={y}"
            );
        }
    }
}

fn assert_rebased_selectable_run(
    full: &Canvas,
    parent: &Canvas,
    area: UiTreeRenderArea,
    source_y: f32,
) {
    let source_run = full
        .text_runs()
        .iter()
        .find(|run| run.text() == "nested selectable text")
        .expect("full render must expose a selectable run");
    let target_run = parent
        .text_runs()
        .iter()
        .find(|run| run.text() == "nested selectable text")
        .expect("partial render must retain the selectable run");
    assert_eq!(area.x + source_run.x(), target_run.x());
    assert_eq!(
        area.y + (source_run.y() as f32 - source_y).round().max(0.0) as usize,
        target_run.y(),
        "selection metadata must use the logical destination, not physical scale division"
    );
    assert_eq!(source_run.width(), target_run.width());
    assert_eq!(source_run.height(), target_run.height());
}

#[path = "tests/partial_fractional_crop.rs"]
mod partial_fractional_crop;

#[path = "tests/partial_canvas_fractional.rs"]
mod partial_canvas_fractional;
use partial_canvas_fractional::render_context;

const VIEWPORT_HEIGHT: usize = 24;
const SCALE: f32 = 1.25;
const SCROLL_ROWS: usize = 4;
