use super::{
    EguiTextCommandSurfaceRootOutput, KucBounds, KucCaretObservation, KucHitTestObservation,
    KucLiveUnicodeObservation, KucUnicodeColorGlyphEvidenceError, UiRect, trace,
};

impl KucLiveUnicodeObservation {
    pub(super) fn measured_glyph(
        output: &EguiTextCommandSurfaceRootOutput,
        range: (usize, usize),
        canvas: UiRect,
    ) -> Result<(KucBounds, f32, f32), KucUnicodeColorGlyphEvidenceError> {
        let raster = &output.evidence_text.raster;
        let glyphs = raster
            .grapheme_bounds
            .iter()
            .filter(|glyph| glyph.byte_start >= range.0 && glyph.byte_end <= range.1)
            .collect::<Vec<_>>();
        let first = glyphs.first().ok_or_else(|| {
            trace(format!(
                "observation glyph range {range:?} is absent (text bytes {}, raster end {:?})",
                raster.text.len(),
                raster.grapheme_bounds.last().map(|glyph| glyph.byte_end)
            ))
        })?;
        let min_x = glyphs
            .iter()
            .map(|glyph| glyph.x)
            .fold(f32::INFINITY, f32::min);
        let min_y = glyphs
            .iter()
            .map(|glyph| glyph.y)
            .fold(f32::INFINITY, f32::min);
        let max_x = glyphs
            .iter()
            .map(|glyph| glyph.x + glyph.width)
            .fold(f32::NEG_INFINITY, f32::max);
        let max_y = glyphs
            .iter()
            .map(|glyph| glyph.y + glyph.height)
            .fold(f32::NEG_INFINITY, f32::max);
        let origin = output.evidence_text.record.texture_bounds;
        let x = origin
            .x
            .saturating_add(min_x.floor() as i32)
            .saturating_sub(canvas.x);
        let y = origin
            .y
            .saturating_add(min_y.floor() as i32)
            .saturating_sub(canvas.y);
        let bounds = KucBounds::new(
            u32::try_from(x).map_err(|_| trace("glyph crop is outside the frame"))?,
            u32::try_from(y).map_err(|_| trace("glyph crop is outside the frame"))?,
            (max_x.ceil() - min_x.floor()).max(1.0) as u32,
            (max_y.ceil() - min_y.floor()).max(1.0) as u32,
        );
        Ok((
            bounds,
            first.x + first.width / 2.0,
            first.y + first.height / 2.0,
        ))
    }
    pub(super) fn observed_hit(
        output: &EguiTextCommandSurfaceRootOutput,
        range: (usize, usize),
        local_x: f32,
        local_y: f32,
        canvas: UiRect,
    ) -> Result<KucHitTestObservation, KucUnicodeColorGlyphEvidenceError> {
        let raster = &output.evidence_text.raster;
        let origin = output.evidence_text.record.texture_bounds;
        let hit = raster
            .hit_test(local_x, local_y)
            .ok_or_else(|| trace("glyph hit test missed"))?;
        if hit.byte_start < range.0 || hit.byte_end > range.1 {
            return Err(trace("glyph hit test range mismatch"));
        }
        Ok(KucHitTestObservation {
            target: raster.text[hit.byte_start..hit.byte_end].to_owned(),
            query_x: (origin.x as f32 + local_x - canvas.x as f32).max(0.0) as u32,
            query_y: (origin.y as f32 + local_y - canvas.y as f32).max(0.0) as u32,
            byte_start: hit.byte_start,
            byte_end: hit.byte_end,
        })
    }
    pub(super) fn relative_caret(
        output: &EguiTextCommandSurfaceRootOutput,
        canvas: UiRect,
    ) -> KucCaretObservation {
        let caret = output.evidence_text.record.frame.selection.caret;
        let caret = UiRect::new(
            caret.x.saturating_sub(canvas.x),
            caret.y.saturating_sub(canvas.y),
            caret.width,
            caret.height,
        );
        KucCaretObservation::from_ui_rect(caret)
    }
}
