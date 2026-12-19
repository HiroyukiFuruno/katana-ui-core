use super::Canvas;

const BACKGROUND: u32 = 0x000000;

const FILL: u32 = 0xffffff;

const BLEND: u32 = 0xff0000;

const ROW0: u32 = 0x111111;

const ROW1: u32 = 0x222222;

const ROW2: u32 = 0x333333;

const ROW3: u32 = 0x444444;

#[test]
fn logical_blend_rect_ignores_a_region_outside_the_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.blend_rect_at_logical_y(0, 4.0, 2, 1.0, BLEND, 128);

    assert!(canvas.pixels().iter().all(|pixel| *pixel == BACKGROUND));
}

#[test]
fn point_and_rect_drawing_ignore_coordinates_outside_the_canvas() {
    let mut canvas = Canvas::new(2, 2, BACKGROUND);

    canvas.fill_rect(2, 0, 1, 1, FILL);
    canvas.set(2, 0, FILL);
    canvas.set(0, 2, FILL);
    canvas.blend(2, 0, BLEND, 255);
    canvas.blend(0, 2, BLEND, 255);
    canvas.blend_rect(3, 3, 1, 1, BLEND, 255);

    assert!(canvas.pixels().iter().all(|pixel| *pixel == BACKGROUND));
    assert_eq!(None, canvas.physical_span_x(2));
    assert_eq!(None, canvas.physical_span_y(2));
    assert_eq!(None, canvas.to_physical_clip(2, 2, 1, 1));
}

#[test]
fn zero_sized_stroke_is_a_noop() {
    let mut canvas = Canvas::new(2, 2, BACKGROUND);

    canvas.stroke_rect(0, 0, 0, 2, FILL);
    canvas.stroke_rect(0, 0, 2, 0, FILL);

    assert!(canvas.pixels().iter().all(|pixel| *pixel == BACKGROUND));
}

#[test]
fn scroll_rect_vertically_moves_scaled_logical_rows() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);
    fill_physical_row(&mut canvas, 0, ROW0);
    fill_physical_row(&mut canvas, 1, ROW0);
    fill_physical_row(&mut canvas, 2, ROW1);
    fill_physical_row(&mut canvas, 3, ROW1);
    fill_physical_row(&mut canvas, 4, ROW2);
    fill_physical_row(&mut canvas, 5, ROW2);

    assert!(canvas.scroll_rect_vertically(0, 0, 4, 3, -1));

    assert_eq!(Some(ROW1), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(ROW1), pixel_at(&canvas, 7, 1));
    assert_eq!(Some(ROW2), pixel_at(&canvas, 0, 2));
    assert_eq!(Some(ROW2), pixel_at(&canvas, 7, 3));
}

#[test]
fn scroll_rect_vertically_moves_down_without_overwriting_source_rows() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);
    fill_physical_row(&mut canvas, 0, ROW0);
    fill_physical_row(&mut canvas, 1, ROW0);
    fill_physical_row(&mut canvas, 2, ROW1);
    fill_physical_row(&mut canvas, 3, ROW1);
    fill_physical_row(&mut canvas, 4, ROW2);
    fill_physical_row(&mut canvas, 5, ROW2);

    assert!(canvas.scroll_rect_vertically(0, 0, 4, 3, 1));

    assert_eq!(Some(ROW0), pixel_at(&canvas, 0, 2));
    assert_eq!(Some(ROW0), pixel_at(&canvas, 7, 3));
    assert_eq!(Some(ROW1), pixel_at(&canvas, 0, 4));
    assert_eq!(Some(ROW1), pixel_at(&canvas, 7, 5));
}

#[test]
fn viewport_y_does_not_duplicate_physical_rows_on_scaled_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);
    let width = canvas.width();
    for x in 0..width {
        canvas.set_physical(x, 0, ROW0);
        canvas.set_physical(x, 1, ROW1);
        canvas.set_physical(x, 2, ROW2);
        canvas.set_physical(x, 3, ROW3);
    }

    let viewport = canvas.viewport_y(0, 2, BACKGROUND);

    assert_eq!(8, viewport.width());
    assert_eq!(4, viewport.height());
    assert_eq!(Some(ROW0), pixel_at(&viewport, 0, 0));
    assert_eq!(Some(ROW1), pixel_at(&viewport, 0, 1));
    assert_eq!(Some(ROW2), pixel_at(&viewport, 0, 2));
    assert_eq!(Some(ROW3), pixel_at(&viewport, 0, 3));
    assert_eq!(Some(ROW0), pixel_at(&viewport, 7, 0));
    assert_eq!(Some(ROW3), pixel_at(&viewport, 7, 3));
}

fn fill_physical_row(canvas: &mut Canvas, y: usize, color: u32) {
    for x in 0..canvas.width() {
        canvas.set_physical(x, y, color);
    }
}

#[path = "canvas_regression_tests/clip_canvas_logical.rs"]
mod clip_canvas_logical;
use clip_canvas_logical::pixel_at;
