use super::*;
use crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;
use crate::text_raster::{PlatformTextGraphemeBounds, PlatformTextRaster};
const ALPHA_CHANNEL: usize = 3;
const RGB_CHANNEL_COUNT: usize = 3;
const RGBA_CHANNEL_COUNT: usize = 4;
const OPAQUE_ALPHA: u8 = 255;

pub(super) struct PixelEvidence;
impl PixelEvidence {
    pub(super) fn assert_matches(
        frame: &EguiTextCommandSurfaceHostRootFrame,
        style: &TextCommandSurfaceStyle,
        bounds: egui::accesskit::Rect,
        raster: &PlatformTextRaster,
        _glyph: &PlatformTextGraphemeBounds,
    ) {
        let (matched, mismatched, matched_chromatic) =
            Self::collect_matches(frame, style, bounds, raster);
        assert_eq!(
            mismatched, 0,
            "every visible glyph pixel must match source-over at {bounds:?}"
        );
        assert!(
            matched > 0,
            "root pixels must contain the independently measured glyph: bounds={bounds:?}, raster={}x{}, opaque={}, visible={}, max_alpha={:?}",
            raster.width,
            raster.height,
            raster
                .rgba_pixels
                .iter()
                .filter(|pixel| pixel[ALPHA_CHANNEL] == 255)
                .count(),
            raster
                .rgba_pixels
                .iter()
                .filter(|pixel| pixel[ALPHA_CHANNEL] > 0)
                .count(),
            raster
                .rgba_pixels
                .iter()
                .map(|pixel| pixel[ALPHA_CHANNEL])
                .max(),
        );
        #[cfg(target_os = "macos")]
        assert!(
            raster
                .grapheme_crop(_glyph, 1.0)
                .unwrap()
                .chromatic_pixel_count()
                > 0,
            "VS16 must select the color glyph"
        );
        if raster.report.color_emoji_font_available {
            assert!(
                matched_chromatic > 0,
                "root must paint the measured color glyph"
            );
        }
    }
    fn collect_matches(
        frame: &EguiTextCommandSurfaceHostRootFrame,
        style: &TextCommandSurfaceStyle,
        bounds: egui::accesskit::Rect,
        raster: &PlatformTextRaster,
    ) -> (usize, usize, usize) {
        let canvas = frame.output.evidence_composite.canvas.ui_rect();
        let pixels = frame.output.rgba_pixels();
        let background = style.text_paint.background_rgba;
        assert_eq!(background[ALPHA_CHANNEL], 255);
        let mut matched = 0;
        let mut mismatched = 0;
        let mut matched_chromatic = 0;
        for (i, pixel) in raster.rgba_pixels.iter().enumerate() {
            if pixel[ALPHA_CHANNEL] == 0 {
                continue;
            }
            let x = (bounds.x0 as f32 + RESULT_TEXT_PADDING_X).round() as i32
                + (i % raster.width) as i32;
            let y = (bounds.y0 as f32 + RESULT_TEXT_PADDING_Y).round() as i32
                + (i / raster.width) as i32;
            assert!(
                x >= canvas.x
                    && y >= canvas.y
                    && x < canvas.x + canvas.width as i32
                    && y < canvas.y + canvas.height as i32,
                "the complete glyph must remain inside the canvas"
            );
            let offset = ((y - canvas.y) as usize * canvas.width as usize
                + (x - canvas.x) as usize)
                * RGBA_CHANNEL_COUNT;
            let expected = expected_glyph_pixel(pixel, &background);
            if pixels[offset..offset + RGBA_CHANNEL_COUNT] == expected {
                if expected != background {
                    matched += 1;
                    if (pixel[0] != pixel[1] || pixel[1] != pixel[2])
                        && (expected[0] != expected[1] || expected[1] != expected[2])
                    {
                        matched_chromatic += 1;
                    }
                }
            } else {
                mismatched += 1;
            }
        }
        (matched, mismatched, matched_chromatic)
    }
}

/* WHY: 本体compositorを呼ばず、回帰の期待画素を独立して計算する。 */
fn expected_glyph_pixel(
    pixel: &[u8; RGBA_CHANNEL_COUNT],
    background: &[u8; RGBA_CHANNEL_COUNT],
) -> [u8; RGBA_CHANNEL_COUNT] {
    let alpha = u32::from(pixel[ALPHA_CHANNEL]);
    let mut expected = [0, 0, 0, OPAQUE_ALPHA];
    for channel in 0..RGB_CHANNEL_COUNT {
        expected[channel] = ((u32::from(pixel[channel]) * alpha
            + u32::from(background[channel]) * (u32::from(OPAQUE_ALPHA) - alpha))
            / u32::from(OPAQUE_ALPHA)) as u8;
    }
    expected
}
