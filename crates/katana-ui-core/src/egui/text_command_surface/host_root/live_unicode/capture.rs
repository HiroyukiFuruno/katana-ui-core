use super::super::super::accesskit_evidence::AccessKitTargetClass;
use super::super::super::root::EguiTextCommandSurfaceRootOutput;
use super::{
    KucAccessKitNodeObservation, KucBounds, KucCaretObservation, KucHitTestObservation,
    KucLiveUnicodeObservation, KucRgbaCropEvidence, KucUnicodeColorGlyphEvidenceError, trace,
};
use crate::render_model::{RGBA_CHANNEL_COUNT, UiRect};
use unicode_segmentation::UnicodeSegmentation;

#[path = "capture/accesskit.rs"]
mod accesskit;
#[path = "capture/geometry.rs"]
mod geometry;

#[cfg(test)]
#[path = "capture_tests.rs"]
mod capture_tests;

impl KucLiveUnicodeObservation {
    pub(crate) fn observe(
        output: &EguiTextCommandSurfaceRootOutput,
        range: (usize, usize),
        frame_serial: u64,
        font_identity: &(Option<String>, String),
    ) -> Result<KucLiveUnicodeObservation, KucUnicodeColorGlyphEvidenceError> {
        if output.evidence_text.record.frame.preedit.is_some() {
            return Err(trace("IME composition has not committed document text"));
        }
        let raster = &output.evidence_text.raster;
        validate_range(&raster.text, range)?;
        let canvas = output.evidence_composite.canvas.ui_rect();
        let (bounds, local_x, local_y) = Self::measured_glyph(output, range, canvas)?;
        let crop = crop_rgba(&output.evidence_composite.rgba_pixels, canvas, bounds)?;
        let hit_test = Self::observed_hit(output, range, local_x, local_y, canvas)?;
        let (accesskit_node_id, accesskit) = Self::observed_accesskit(output, canvas);
        let frame = output.frame();
        let caret = Self::relative_caret(output, canvas);
        Ok(KucLiveUnicodeObservation {
            final_text: raster.text.clone(),
            observed_range: range,
            scalars: raster.text[range.0..range.1]
                .chars()
                .map(u32::from)
                .collect(),
            measurement: bounds,
            caret,
            hit_test,
            crop,
            accesskit,
            accesskit_node_id,
            root_id: frame.identity().to_owned(),
            frame_id: format!("{}:{frame_serial}", frame.identity()),
            root_frame_hash: frame.record_hash().to_owned(),
            root_rgba_hash: frame.rgba_hash().to_owned(),
            root_record_hash: frame.record_hash().to_owned(),
            font_identity: font_identity.clone(),
            frame_serial,
            state_revision: frame.state_revision(),
            event_correlation: output
                .events()
                .current_context()
                .correlation_fingerprint()
                .to_owned(),
            canvas,
        })
    }
}

pub(super) fn validate_range(
    text: &str,
    range: (usize, usize),
) -> Result<(), KucUnicodeColorGlyphEvidenceError> {
    if range.0 >= range.1 || text.get(range.0..range.1).is_none() {
        return Err(trace("invalid UTF-8 observation range"));
    }
    let boundary = |position| {
        position == text.len()
            || text
                .grapheme_indices(true)
                .any(|(start, _)| start == position)
    };
    if !boundary(range.0) || !boundary(range.1) {
        return Err(trace("observation splits a grapheme"));
    }
    Ok(())
}

fn crop_rgba(
    pixels: &[u8],
    canvas: UiRect,
    bounds: KucBounds,
) -> Result<KucRgbaCropEvidence, KucUnicodeColorGlyphEvidenceError> {
    let right = bounds
        .x
        .checked_add(bounds.width)
        .ok_or_else(|| trace("crop overflow"))?;
    let bottom = bounds
        .y
        .checked_add(bounds.height)
        .ok_or_else(|| trace("crop overflow"))?;
    if right > canvas.width || bottom > canvas.height {
        return Err(trace("crop is not fully visible"));
    }
    let mut output = Vec::new();
    for y in bounds.y..bottom {
        for x in bounds.x..right {
            let offset = (y as usize)
                .checked_mul(canvas.width as usize)
                .and_then(|row| row.checked_add(x as usize))
                .and_then(|pixel| pixel.checked_mul(RGBA_CHANNEL_COUNT))
                .ok_or_else(|| trace("crop overflow"))?;
            let pixel = pixels
                .get(offset..offset + RGBA_CHANNEL_COUNT)
                .ok_or_else(|| trace("crop pixel missing"))?;
            output.push([pixel[0], pixel[1], pixel[2], pixel[RGBA_CHANNEL_COUNT - 1]]);
        }
    }
    Ok(KucRgbaCropEvidence::new(bounds, output))
}
