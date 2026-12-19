use super::*;

#[test]
fn canvas_edge_contracts_cover_empty_clip_blit_selection_and_viewport() {
    assert!(CanvasClip::from_rect(4, 4, 0, 0, 4, 4).is_none());

    let source = Canvas::new(2, 2, FILL);
    let mut target = Canvas::new(2, 2, BACKGROUND);
    let request = PhysicalCanvasBlitRequest {
        dest_x: 0,
        dest_y: 3,
        dest_logical_x: 0,
        dest_logical_y: 3,
        width: 2,
        height: 1,
        source_y: 0,
        source_logical_y: 0.0,
    };
    assert!(target.copy_unclipped_canvas_row(&source, request, 0, 0));
    let zero_width = PhysicalCanvasBlitRequest {
        dest_y: 0,
        width: 0,
        ..request
    };
    assert!(target.copy_unclipped_canvas_row(&source, zero_width, 0, 0));

    assert_eq!(
        None,
        target.copy_text_in_selection(Some((0, 0)), Some((1, 1)))
    );
    target.record_text_run("", 0, 0, 1, 1);
    assert!(target.text_runs().is_empty());

    let empty = Canvas::new(0, 2, BACKGROUND);
    let viewport = empty.viewport_y(0, 1, FILL);
    assert_eq!(0, viewport.width());
    assert_eq!(1, viewport.logical_height());
}

#[test]
fn clip_prevents_children_from_painting_outside_parent_bounds() {
    let mut canvas = Canvas::new(12, 8, BACKGROUND);

    canvas.with_clip(3, 2, 5, 4, &mut |canvas| {
        canvas.fill_rect(0, 0, 12, 8, FILL);
        canvas.set(1, 1, FILL);
    });

    assert_eq!(Some(FILL), pixel_at(&canvas, 3, 2));
    assert_eq!(Some(FILL), pixel_at(&canvas, 7, 5));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 2, 2));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 8, 5));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 1, 1));
}

#[test]
fn nested_clips_use_the_intersection_of_parent_and_child_bounds() {
    let mut canvas = Canvas::new(12, 8, BACKGROUND);

    canvas.with_clip(2, 1, 7, 5, &mut |canvas| {
        canvas.with_clip(5, 3, 6, 4, &mut |canvas| {
            canvas.fill_rect(0, 0, 12, 8, FILL);
        });
    });

    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 4, 3));
    assert_eq!(Some(FILL), pixel_at(&canvas, 5, 3));
    assert_eq!(Some(FILL), pixel_at(&canvas, 8, 5));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 9, 5));
}

#[test]
fn clip_applies_to_alpha_blending() {
    let mut canvas = Canvas::new(6, 4, BACKGROUND);

    canvas.with_clip(2, 1, 2, 2, &mut |canvas| {
        canvas.blend_rect(0, 0, 6, 4, BLEND, 255);
    });

    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 1, 1));
    assert_eq!(Some(BLEND), pixel_at(&canvas, 2, 1));
    assert_eq!(Some(BLEND), pixel_at(&canvas, 3, 2));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 4, 2));
}

#[test]
fn logical_fill_rect_and_set_are_scaled_on_high_dpi_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.fill_rect(1, 1, 1, 1, FILL);
    canvas.set(0, 0, FILL);

    assert_eq!(Some(FILL), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(FILL), pixel_at(&canvas, 1, 0));
    assert_eq!(Some(FILL), pixel_at(&canvas, 0, 1));
    assert_eq!(Some(FILL), pixel_at(&canvas, 1, 1));
    assert_eq!(Some(FILL), pixel_at(&canvas, 2, 2));
    assert_eq!(Some(FILL), pixel_at(&canvas, 3, 3));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 4, 3));
}

#[test]
fn logical_blend_paints_full_logical_pixel_on_high_dpi_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.blend(0, 0, BLEND, 255);

    assert_eq!(Some(BLEND), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(BLEND), pixel_at(&canvas, 1, 0));
    assert_eq!(Some(BLEND), pixel_at(&canvas, 0, 1));
    assert_eq!(Some(BLEND), pixel_at(&canvas, 1, 1));
}

#[test]
fn logical_stroke_rect_uses_logical_border_width() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.stroke_rect(1, 1, 2, 2, FILL);

    assert_eq!(Some(FILL), pixel_at(&canvas, 2, 2));
    assert_eq!(Some(FILL), pixel_at(&canvas, 5, 5));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 6, 6));
}

#[test]
fn with_clip_keeps_logical_coordinates_for_scaled_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.with_clip(1, 1, 1, 1, &mut |canvas| {
        canvas.fill_rect(0, 0, 4, 4, FILL);
    });

    assert_eq!(Some(FILL), pixel_at(&canvas, 2, 2));
    assert_eq!(Some(FILL), pixel_at(&canvas, 3, 3));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 1, 2));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 4, 3));
}

#[test]
fn with_clip_limits_round_rect_draw_to_clip_area_on_scaled_canvas() {
    let mut canvas = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);

    canvas.with_clip(1, 1, 2, 2, &mut |canvas| {
        canvas.fill_round_rect(0, 0, 4, 4, 0, FILL);
    });

    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 1, 1));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 7, 7));
    assert_eq!(Some(BACKGROUND), pixel_at(&canvas, 0, 0));
    assert_eq!(Some(FILL), pixel_at(&canvas, 2, 2));
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}
