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
mod tests {
    use super::*;

    const SURFACE_SIZE: egui::Vec2 = egui::vec2(640.0, 240.0);
    const ACCESSKIT_WIDTH: f64 = 100.0;
    const ACCESSKIT_HEIGHT: f64 = 24.0;

    fn input() -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SURFACE_SIZE)),
            ..Default::default()
        }
    }

    fn rendered_root_output() -> (
        super::super::KucNativeUnicodeEvidenceSession,
        crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
    ) {
        let mut session = super::super::KucNativeUnicodeEvidenceSession::new(
            super::super::KucUnicodeColorGlyphEvidenceOptions::default(),
        )
        .expect("platform emoji font must be installed for the root contract");
        let mut rendered = None;
        let mut output = session.context.run_ui(input(), |ui| {
            rendered = Some(session.root.show(ui, &super::super::surface::trace_style()));
        });
        output.textures_delta.clear();
        (
            session,
            rendered
                .expect("root closure must run")
                .expect("root frame must render"),
        )
    }

    fn accesskit_update(value: &str) -> egui::accesskit::TreeUpdate {
        let mut node = egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput);
        node.set_bounds(egui::accesskit::Rect {
            x0: 0.0,
            y0: 0.0,
            x1: ACCESSKIT_WIDTH,
            y1: ACCESSKIT_HEIGHT,
        });
        node.set_value(value);
        egui::accesskit::TreeUpdate {
            nodes: vec![(1.into(), node)],
            tree: None,
            tree_id: egui::accesskit::TreeId::ROOT,
            focus: 1.into(),
        }
    }

    #[test]
    fn checked_u32_rejects_values_outside_the_evidence_contract() {
        assert_eq!(
            checked_u32(17_usize, "unused").expect("small values fit"),
            17
        );
        assert!(matches!(
            checked_u32(u64::MAX, "width overflow"),
            Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "width overflow"
        ));
    }

    #[test]
    fn committed_range_rejects_underflow_mismatch_and_utf8_split() {
        let (session, mut root_output) = rendered_root_output();
        let update = accesskit_update(&root_output.evidence_text.raster.text);
        root_output.evidence_text.record.frame.caret = 0;
        assert!(matches!(
            extract(&session.root, &root_output, &update, "日本語", 1),
            Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "committed range underflow"
        ));

        root_output.evidence_text.record.frame.caret = 3;
        assert!(matches!(
            extract(&session.root, &root_output, &update, "x", 1),
            Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "committed range does not match commit"
        ));

        root_output.evidence_text.record.frame.caret = 1;
        assert!(matches!(
            extract(&session.root, &root_output, &update, "x", 1),
            Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "committed range does not match commit"
        ));
    }

    #[test]
    fn extract_rejects_a_missing_control_scalar_after_rendering() {
        let (session, mut root_output) = rendered_root_output();
        root_output.evidence_text.raster.text =
            root_output.evidence_text.raster.text.replace('☆', "");
        let update = accesskit_update(&root_output.evidence_text.raster.text);

        assert!(matches!(
            extract(&session.root, &root_output, &update, "", 1),
            Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "native star/control scalar range missing"
        ));
    }

    #[test]
    fn extract_rejects_a_committed_range_end_that_does_not_fit_u32() {
        let (session, mut root_output) = rendered_root_output();
        root_output.evidence_text.record.frame.caret = usize::MAX;
        let update = accesskit_update(&root_output.evidence_text.raster.text);

        assert!(matches!(
            extract(&session.root, &root_output, &update, "", 1),
            Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
                if message == "committed range end overflow"
        ));
    }
}
