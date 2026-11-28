use super::{Canvas, RgbaBlitRequest};
use crate::visual::ui_tree_canvas_types::{CanvasBlitRequest, RgbaSourceRect, UiTreeRenderArea};

const BACKGROUND: u32 = 0x000000;
const SOURCE_CANVAS_WIDTH: usize = 8;
const DESTINATION_EDGE_X: usize = 3;
const LOGICAL_DIMENSION: u32 = 2;
const RETINA_DIMENSION: u32 = 4;

#[test]
fn rgba_blit_covers_empty_logical_clipped_and_alpha_samples() {
    let mut canvas = Canvas::new(4, 2, 0x202020);
    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &[],
        width: 0,
        height: 0,
        source: RgbaSourceRect::full(0, 0),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            scroll_y: 0.0,
        },
    });

    let rgba = vec![
        255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 255, 255, 255, 255,
    ];
    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 4,
        height: 1,
        source: RgbaSourceRect::full(4, 1),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 4,
            height: 1,
            scroll_y: 0.0,
        },
    });
    assert_eq!(0xff0000, canvas.pixels()[0]);
    assert_eq!(0x202020, canvas.pixels()[2]);

    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 4,
        height: 1,
        source: RgbaSourceRect::full(4, 1),
        area: UiTreeRenderArea {
            x: 100,
            y: 100,
            width: 2,
            height: 1,
            scroll_y: 0.0,
        },
    });
}

#[test]
fn canvas_and_rgba_blits_stop_at_every_source_and_destination_boundary() {
    let source = Canvas::new(SOURCE_CANVAS_WIDTH, 1, 0x123456);
    let mut target = Canvas::new(4, 1, BACKGROUND);
    blit_canvas_at_destination_boundary(&mut target, &source);
    assert_eq!(0x123456, target.pixels()[3]);
    blit_rgba_source_boundaries(&mut target);
    blit_transparent_retina(&mut target);
}

fn blit_canvas_at_destination_boundary(target: &mut Canvas, source: &Canvas) {
    target.blit_canvas(
        source,
        CanvasBlitRequest {
            dest_x: DESTINATION_EDGE_X,
            dest_y: 0,
            width: SOURCE_CANVAS_WIDTH,
            height: 1,
            source_y: 0,
        },
    );
}

fn blit_rgba_source_boundaries(target: &mut Canvas) {
    blit_rgba_rectangles(
        target,
        vec![255; 2 * 2 * 4],
        LOGICAL_DIMENSION,
        LOGICAL_DIMENSION,
        [(0.0, 2.0), (2.0, 0.0)],
    );
    blit_rgba_rectangles(
        target,
        vec![255; RETINA_DIMENSION as usize * RETINA_DIMENSION as usize * 4],
        RETINA_DIMENSION,
        RETINA_DIMENSION,
        [
            (0.0, RETINA_DIMENSION as f32),
            (RETINA_DIMENSION as f32, 0.0),
        ],
    );
}

fn blit_rgba_rectangles<const N: usize>(
    target: &mut Canvas,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    origins: [(f32, f32); N],
) {
    for (x, y) in origins {
        target.blit_rgba(RgbaBlitRequest {
            rgba: &rgba,
            width,
            height,
            source: RgbaSourceRect {
                x,
                y,
                width: width as f32,
                height: height as f32,
            },
            area: UiTreeRenderArea {
                x: 0,
                y: 0,
                width: LOGICAL_DIMENSION as usize,
                height: LOGICAL_DIMENSION as usize,
                scroll_y: 0.0,
            },
        });
    }
}

fn blit_transparent_retina(target: &mut Canvas) {
    let rgba = vec![0; 2 * 2 * 4];
    target.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: LOGICAL_DIMENSION,
        height: LOGICAL_DIMENSION,
        source: RgbaSourceRect::full(LOGICAL_DIMENSION, LOGICAL_DIMENSION),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            scroll_y: 0.0,
        },
    });
}
