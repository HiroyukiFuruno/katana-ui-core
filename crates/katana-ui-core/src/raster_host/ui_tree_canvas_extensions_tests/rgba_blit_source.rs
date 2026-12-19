use super::*;

#[test]
fn rgba_blit_uses_interpolated_samples_when_scaling_image_surface() {
    let mut canvas = Canvas::new(3, 1, BACKGROUND);
    let rgba = vec![255, 0, 0, 255, 0, 0, 255, 255];

    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 2,
        height: 1,
        source: RgbaSourceRect::full(2, 1),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 3,
            height: 1,
            scroll_y: 0.0,
        },
    });

    assert_eq!(0xff0000, canvas.pixels()[0]);
    assert_ne!(0xff0000, canvas.pixels()[1]);
    assert_ne!(0x0000ff, canvas.pixels()[1]);
    assert_eq!(0x800080, canvas.pixels()[1]);
}

#[test]
fn rgba_blit_uses_distinct_source_pixels_on_scaled_canvas() {
    let mut canvas = Canvas::new_scaled(1, 1, 2.0, BACKGROUND);
    let rgba = vec![255, 0, 0, 255, 0, 0, 255, 255];

    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 2,
        height: 1,
        source: RgbaSourceRect::full(2, 1),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            scroll_y: 0.0,
        },
    });

    assert_eq!(0xff0000, canvas.pixels()[0]);
    assert_eq!(0x0000ff, canvas.pixels()[1]);
}

#[test]
fn retina_rgba_blit_bottom_clip_preserves_unclipped_source_scale() {
    let mut canvas = Canvas::new_scaled(1, 2, 2.0, BACKGROUND);
    let rgba = vertical_row_rgba(2, 8);

    canvas.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 2,
        height: 8,
        source: RgbaSourceRect::full(2, 8),
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 1,
            height: 4,
            scroll_y: 0.0,
        },
    });

    assert_eq!(
        0x3c0000,
        canvas.pixels()[3 * canvas.width()],
        "bottom-clipped retina blit must keep the original target scale and draw the top visible slice"
    );
}

#[test]
fn rgba_blit_stops_when_scaled_source_region_exceeds_source_pixels() {
    let rgba = vec![
        255, 0, 0, 255, 0, 0, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255,
    ];
    let source = RgbaSourceRect {
        x: 0.0,
        y: 0.0,
        width: 4.0,
        height: 4.0,
    };

    let mut logical = Canvas::new(4, 4, BACKGROUND);
    logical.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 2,
        height: 2,
        source,
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 4,
            height: 4,
            scroll_y: 0.0,
        },
    });
    assert_ne!(BACKGROUND, logical.pixels()[0]);
    assert_eq!(BACKGROUND, logical.pixels()[3]);
    assert_eq!(BACKGROUND, logical.pixels()[logical.width() * 2]);

    let mut retina = Canvas::new_scaled(4, 4, 2.0, BACKGROUND);
    retina.blit_rgba(RgbaBlitRequest {
        rgba: &rgba,
        width: 2,
        height: 2,
        source,
        area: UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 4,
            height: 4,
            scroll_y: 0.0,
        },
    });
    assert_ne!(BACKGROUND, retina.pixels()[0]);
    assert_ne!(BACKGROUND, retina.pixels()[3]);
    assert_eq!(BACKGROUND, retina.pixels()[4]);
    assert_eq!(BACKGROUND, retina.pixels()[retina.width() * 4]);
}

pub(super) fn vertical_row_rgba(width: u32, height: u32) -> Vec<u8> {
    const ROW_RED_STEP: u32 = 20;
    let mut rgba = Vec::new();
    for y in 0..height {
        for _ in 0..width {
            rgba.push((y * ROW_RED_STEP) as u8);
            rgba.push(0);
            rgba.push(0);
            rgba.push(u8::MAX);
        }
    }
    rgba
}
