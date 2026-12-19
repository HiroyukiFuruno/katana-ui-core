use super::EguiStatusBarAdapter;

use crate::molecule::{
    ProgressMeterShape, ProgressMeterSpec, StatusBar, StatusBarAction, StatusBarEvent,
    StatusBarMode, StatusBarPopoverSpec, StatusBarSegment,
};

use crate::render_model::{RGBA_CHANNEL_COUNT, UiTone};

use crate::egui::status_bar::{
    StatusBarPaintOperation, StatusBarPaintOperationKind, StatusBarPaintTexture,
};

const LINEAR_PROGRESS_PERCENT: u8 = 50;

const RING_PROGRESS_PERCENT: u8 = 75;

const PIE_PROGRESS_PERCENT: u8 = 40;

const PROGRESS_FILL_HEIGHT_PX: u32 = 3;

const PROGRESS_BACKGROUND_RGBA: [u8; RGBA_CHANNEL_COUNT] = [80, 80, 80, 255];

const SUCCESS_PROGRESS_RGBA: [u8; RGBA_CHANNEL_COUNT] = [100, 210, 145, 255];

const WARNING_PROGRESS_RGBA: [u8; RGBA_CHANNEL_COUNT] = [240, 190, 75, 255];

fn progress_shape_status() -> StatusBar {
    StatusBar::new("progress-shapes")
        .mode(StatusBarMode::MultiSegment)
        .segment(
            StatusBarSegment::new("linear", "Linear").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Linear, LINEAR_PROGRESS_PERCENT)
                    .tone(UiTone::Accent),
            ),
        )
        .segment(
            StatusBarSegment::new("ring", "Ring").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Ring, RING_PROGRESS_PERCENT)
                    .tone(UiTone::Success),
            ),
        )
        .segment(
            StatusBarSegment::new("ring-warning", "Ring warning").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Ring, RING_PROGRESS_PERCENT)
                    .tone(UiTone::Warning),
            ),
        )
        .segment(
            StatusBarSegment::new("pie", "Pie").progress(
                ProgressMeterSpec::new(ProgressMeterShape::Pie, PIE_PROGRESS_PERCENT)
                    .tone(UiTone::Warning),
            ),
        )
}

fn assert_progress_texture_contract(operations: &[StatusBarPaintOperation]) {
    let ring = progress_texture(
        operations,
        "progress:ring:75:14x14:80-80-80-255:100-210-145-255",
    );
    let ring_warning = progress_texture(
        operations,
        "progress:ring:75:14x14:80-80-80-255:240-190-75-255",
    );
    let pie = progress_texture(operations, "progress:pie:40");
    assert_eq!(
        ring.identity,
        "status-bar-progress:ring:75:14x14:80-80-80-255:100-210-145-255"
    );
    assert_eq!(
        pie.identity,
        "status-bar-progress:pie:40:14x14:80-80-80-255:240-190-75-255"
    );
    assert_ne!(ring.identity, ring_warning.identity);
    assert_eq!(center_pixel(ring), [0; RGBA_CHANNEL_COUNT]);
    assert_eq!(center_pixel(pie), WARNING_PROGRESS_RGBA);
    for (texture, foreground) in [
        (ring, SUCCESS_PROGRESS_RGBA),
        (ring_warning, WARNING_PROGRESS_RGBA),
        (pie, WARNING_PROGRESS_RGBA),
    ] {
        let (pixel_chunks, remainder) = texture.rgba_pixels.as_chunks::<RGBA_CHANNEL_COUNT>();
        assert!(remainder.is_empty());
        assert!(pixel_chunks.iter().any(|pixel| pixel == &foreground));
        assert!(
            pixel_chunks
                .iter()
                .any(|pixel| pixel == &PROGRESS_BACKGROUND_RGBA)
        );
    }
}

fn progress_texture<'a>(
    operations: &'a [StatusBarPaintOperation],
    identity_fragment: &str,
) -> &'a StatusBarPaintTexture {
    operations
        .iter()
        .find_map(|operation| match &operation.kind {
            StatusBarPaintOperationKind::Texture { texture, .. }
                if texture.identity.contains(identity_fragment) =>
            {
                Some(texture)
            }
            _ => None,
        })
        .expect("shape-specific progress texture is recorded")
}

fn center_pixel(texture: &StatusBarPaintTexture) -> [u8; RGBA_CHANNEL_COUNT] {
    let pixel = (texture.height / 2 * texture.width + texture.width / 2) as usize;
    let start = pixel * RGBA_CHANNEL_COUNT;
    [
        texture.rgba_pixels[start],
        texture.rgba_pixels[start + 1],
        texture.rgba_pixels[start + 2],
        texture.rgba_pixels[start + RGBA_CHANNEL_COUNT - 1],
    ]
}

fn assert_linear_progress_operations(operations: &[StatusBarPaintOperation]) {
    let progress_fills = operations
        .iter()
        .filter(|operation| {
            matches!(
                operation.kind,
                StatusBarPaintOperationKind::Fill { bounds, .. }
                    if bounds.height == PROGRESS_FILL_HEIGHT_PX
                        && bounds.width > PROGRESS_FILL_HEIGHT_PX
            )
        })
        .count();
    assert_eq!(
        progress_fills, 2,
        "linear progress records its background and foreground fills"
    );
}

#[path = "status_bar_tests/adapter_unit_escape.rs"]
mod adapter_unit_escape;
