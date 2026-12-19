#[path = "observations/parts.rs"]
mod parts;

use super::super::crop_observation;
use super::super::{CONTROL_STAR_TEXT, KucUnicodeColorGlyphEvidenceError, STAR_TEXT};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceRoot, EguiTextCommandSurfaceRootEventTransport,
    EguiTextCommandSurfaceRootOutput, KucRootEventBatchForwarder,
};
use crate::native_ime_evidence::{
    AccessKitObservation, Bounds, HitTestObservation, NativeFrameObservations,
    NativeObservationHashes, RgbaCropObservation,
};

type Observation = (
    NativeFrameObservations,
    RgbaCropObservation,
    NativeObservationHashes,
);

pub(super) fn extract(
    root: &EguiTextCommandSurfaceRoot,
    output: &EguiTextCommandSurfaceRootOutput,
    update: &egui::accesskit::TreeUpdate,
    commit: &str,
    serial: u64,
) -> Result<Observation, KucUnicodeColorGlyphEvidenceError> {
    let (hit_tests, rgba_crop) = parts::crop_observations(output)?;
    let frame = output.frame();
    let accesskit = parts::accesskit_observation(update)?;
    let (committed_range_start, committed_range_end) = parts::committed_range(output, commit)?;
    let frame_observations = NativeFrameObservations {
        final_text: output.evidence_text.raster.text.clone(),
        committed_text: commit.to_owned(),
        committed_range_start,
        committed_range_end,
        /* WHY: glyph画像は末尾の合法な1px caretを含まないため、
         * compositeとhit-testが使うretained frameの実座標系を採用する。 */
        measurement_width: output.evidence_text.record.frame.viewport_bounds.width,
        measurement_height: output.evidence_text.record.frame.viewport_bounds.height,
        caret: bounds(output.evidence_text.record.frame.selection.caret),
        hit_tests,
        accesskit,
        root_id: frame.identity().to_owned(),
        frame_id: format!("{}/{serial}", frame.identity()),
    };
    let hashes = parts::observation_hashes(root, output, &frame_observations)?;
    Ok((frame_observations, rgba_crop, hashes))
}

fn crop_for_target(
    output: &EguiTextCommandSurfaceRootOutput,
    raster: &crate::text_raster::PlatformTextRaster,
    texture: crate::render_model::UiRect,
    target: &str,
    text: &str,
) -> Result<
    (
        crate::egui::text_command_surface::unicode_evidence::model::KucRgbaCropEvidence,
        HitTestObservation,
    ),
    KucUnicodeColorGlyphEvidenceError,
> {
    let range = require(
        crop_observation::find_range(&raster.text, text),
        "native star/control scalar range missing",
    )?;
    let local = crop_observation::bounds_for_range(raster, range)?;
    let hit = crop_observation::hit_test_observation(target, raster, local)?;
    let target_bounds = Bounds {
        x: local.x,
        y: local.y,
        width: local.width,
        height: local.height,
    };
    let hit_test = HitTestObservation {
        target: hit.target,
        target_bounds: target_bounds.clone(),
        range_start: checked_u32(hit.byte_start, "hit-test start overflow")?,
        range_end: checked_u32(hit.byte_end, "hit-test end overflow")?,
        query_x: hit.query_x,
        query_y: hit.query_y,
    };
    let bounds = super::super::model::KucBounds::new(
        local.x.saturating_add(texture.x.max(0) as u32),
        local.y.saturating_add(texture.y.max(0) as u32),
        local.width,
        local.height,
    );
    let crop = crop_observation::crop_for_composite(
        output.rgba_pixels(),
        output.frame().dimensions().width(),
        bounds,
    )?;
    Ok((crop, hit_test))
}

fn bounds(rect: crate::render_model::UiRect) -> Bounds {
    Bounds {
        x: rect.x.max(0) as u32,
        y: rect.y.max(0) as u32,
        width: rect.width,
        height: rect.height,
    }
}

fn require<T>(
    value: Option<T>,
    message: &'static str,
) -> Result<T, KucUnicodeColorGlyphEvidenceError> {
    value.ok_or_else(|| trace(message))
}

fn checked_u32<T>(value: T, message: &'static str) -> Result<u32, KucUnicodeColorGlyphEvidenceError>
where
    T: TryInto<u32>,
{
    value.try_into().map_err(|_| trace(message))
}

fn forwarding_error<E: std::fmt::Debug>(error: E) -> KucUnicodeColorGlyphEvidenceError {
    trace(&format!("native root forwarding failed: {error:?}"))
}

fn trace(message: &str) -> KucUnicodeColorGlyphEvidenceError {
    KucUnicodeColorGlyphEvidenceError::RootTrace(message.to_owned())
}

struct EvidenceSink;

impl KucRootEventBatchForwarder for EvidenceSink {
    type Error = std::convert::Infallible;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        /* WHY: 計測専用 host は通知を一度消費し、実際の root が発行する forwarding receipt を証跡に結合する。 */
        drop(transport);
        Ok(())
    }
}

#[cfg(test)]
#[path = "observations/tests.rs"]
mod tests;
