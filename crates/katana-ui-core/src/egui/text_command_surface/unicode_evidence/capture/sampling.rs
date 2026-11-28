use super::super::constants::{CONTROL_STAR_TEXT, STAR_TEXT, ZWJ_TEXT};
use super::super::model::{KucHitTestObservation, KucRgbaCropEvidence};
use super::super::runner::CapturedFrame;
use super::{KucUnicodeColorGlyphEvidenceError, crop_observation, required_range};

pub(super) struct GlyphSamples {
    pub(super) star_crop: KucRgbaCropEvidence,
    pub(super) control_crop: KucRgbaCropEvidence,
    pub(super) hit_tests: Vec<KucHitTestObservation>,
}
pub(super) fn sample_glyphs(
    committed: &CapturedFrame,
    final_text: &str,
) -> Result<GlyphSamples, KucUnicodeColorGlyphEvidenceError> {
    let star_range = required_range(final_text, STAR_TEXT)?;
    let control_range = required_range(final_text, CONTROL_STAR_TEXT)?;
    let zwj_range = required_range(final_text, ZWJ_TEXT)?;
    let raster = &committed.output.evidence_text.raster;
    let texture_bounds = committed.output.evidence_text.record.texture_bounds;
    let offset_bounds = |range| {
        let mut bounds = crop_observation::bounds_for_range(raster, range)?;
        bounds.x = bounds.x.saturating_add(texture_bounds.x.max(0) as u32);
        bounds.y = bounds.y.saturating_add(texture_bounds.y.max(0) as u32);
        Ok(bounds)
    };
    let star_bounds = offset_bounds(star_range)?;
    let control_bounds = offset_bounds(control_range)?;
    let zwj_bounds = offset_bounds(zwj_range)?;
    let canvas_width = committed.output.evidence_composite.canvas.ui_rect().width;
    let composite = &committed.output.evidence_composite.rgba_pixels;
    let star_crop = crop_observation::crop_for_composite(composite, canvas_width, star_bounds)?;
    let control_crop =
        crop_observation::crop_for_composite(composite, canvas_width, control_bounds)?;
    let hit_tests = vec![
        crop_observation::hit_test_observation("star", raster, star_bounds)?,
        crop_observation::hit_test_observation("control_star", raster, control_bounds)?,
        crop_observation::hit_test_observation("zwj", raster, zwj_bounds)?,
    ];
    Ok(GlyphSamples {
        star_crop,
        control_crop,
        hit_tests,
    })
}
