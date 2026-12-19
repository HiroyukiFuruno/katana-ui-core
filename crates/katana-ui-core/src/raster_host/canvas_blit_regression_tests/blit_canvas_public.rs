use super::*;

#[test]
fn public_canvas_blit_resamples_logical_pixels_across_scales() {
    let mut source = Canvas::new(2, 2, BACKGROUND);
    source.set(0, 0, 0x112233);
    source.set(1, 0, 0x445566);
    source.set(0, 1, 0x778899);
    source.set(1, 1, 0xaabbcc);
    let mut target = Canvas::new_scaled(2, 2, 2.0, BACKGROUND);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 2,
            height: 2,
            source_y: 0,
        },
    );

    assert_eq!(0x112233, target.pixels()[0]);
    assert_eq!(0x112233, target.pixels()[1]);
    assert_eq!(0x445566, target.pixels()[2]);
    assert_eq!(0x778899, target.pixels()[2 * target.width()]);
    assert_eq!(0xaabbcc, target.pixels()[3 * target.width() + 3]);
}

#[test]
fn public_canvas_blit_advances_from_fractional_scale_crop_origin() {
    let mut source = Canvas::new_scaled(2, 3, 1.25, BACKGROUND);
    for (y, color) in [0x112233, 0x445566, 0x778899, 0xaabbcc]
        .into_iter()
        .enumerate()
    {
        for x in 0..source.width() {
            source.set_physical(x, y, color);
        }
    }
    let mut target = Canvas::new(2, 2, BACKGROUND);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 2,
            height: 2,
            source_y: 1,
        },
    );

    assert_eq!(0x445566, target.pixels()[0]);
    assert_eq!(0xaabbcc, target.pixels()[target.width()]);
}

#[test]
fn public_canvas_blit_resamples_equal_scale_when_logical_phase_differs() {
    let mut source = Canvas::new_scaled_with_logical_phase(1, 3, 1.25, 0, 1.0, BACKGROUND);
    for (y, color) in [0x112233, 0x112233, 0x445566, 0x778899]
        .into_iter()
        .enumerate()
    {
        source.set_physical(0, y, color);
    }
    let mut target = Canvas::new_scaled_with_logical_phase(1, 3, 1.25, 0, 0.0, BACKGROUND);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 1,
            height: 3,
            source_y: 0,
        },
    );

    assert_eq!(&[0x112233, 0x445566, 0x445566, 0x778899], target.pixels());
}

#[test]
fn public_canvas_blit_resamples_equal_phase_when_destination_offset_differs() {
    let mut source = Canvas::new_scaled(1, 2, 1.25, BACKGROUND);
    for (y, color) in [0x112233, 0x445566, 0x445566].into_iter().enumerate() {
        source.set_physical(0, y, color);
    }
    let mut target = Canvas::new_scaled(1, 3, 1.25, BACKGROUND);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 1,
            width: 1,
            height: 1,
            source_y: 0,
        },
    );

    assert_eq!(
        &[BACKGROUND, 0x112233, 0x112233, BACKGROUND],
        target.pixels()
    );
}

#[test]
fn canvas_blit_resamples_equal_scale_from_an_unaligned_physical_source_row() {
    let mut source = Canvas::new_scaled(1, 2, 1.25, BACKGROUND);
    source.set_physical(0, 2, 0x112233);
    let mut target = Canvas::new_scaled(1, 2, 1.25, BACKGROUND);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 1,
            height: 1,
            source_y: 2,
        },
    );

    assert_eq!(0x112233, target.pixels()[0]);
}

#[test]
fn canvas_blit_applies_partial_clip_when_row_copy_is_not_fully_visible() {
    let mut source = Canvas::new(3, 1, BACKGROUND);
    source.set(0, 0, 0x112233);
    source.set(1, 0, 0x445566);
    source.set(2, 0, 0x778899);
    let mut target = Canvas::new(3, 1, BACKGROUND);

    target.with_clip(1, 0, 1, 1, &mut |canvas| {
        canvas.blit_canvas(
            &source,
            CanvasBlitRequest {
                dest_x: 0,
                dest_y: 0,
                width: 3,
                height: 1,
                source_y: 0,
            },
        );
    });

    assert_eq!(&[BACKGROUND, 0x445566, BACKGROUND], target.pixels());
}
