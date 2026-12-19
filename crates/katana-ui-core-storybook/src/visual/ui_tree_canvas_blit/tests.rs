use super::{Canvas, CanvasBlitRequest};

#[test]
fn aligned_blit_ignores_destination_clipped_extent() {
    let source = Canvas::new_scaled(2, 1, 1.25, 0x000000);
    let target = Canvas::new_scaled(1, 1, 1.25, 0x000000);

    assert!(target.has_aligned_logical_blit_boundaries(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 2,
            height: 1,
            source_y: 0,
        },
    ));
}

#[test]
fn aligned_blit_keeps_the_final_physical_row_after_a_source_crop() {
    let mut source = Canvas::new_scaled(1, 2, 1.25, 0x000000);
    source.set_physical(0, 1, 0x112233);
    source.set_physical(0, 2, 0x445566);
    let mut target = Canvas::new_scaled_with_logical_phase(1, 2, 1.25, 0, 1.0, 0x000000);

    target.blit_canvas(
        &source,
        CanvasBlitRequest {
            dest_x: 0,
            dest_y: 0,
            width: 1,
            height: 2,
            source_y: 1,
        },
    );

    assert_eq!(&[0x112233, 0x445566, 0x000000], target.pixels());
}
