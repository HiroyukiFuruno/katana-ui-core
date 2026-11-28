use super::{
    AccessKitObservation, Bounds, CONTROL_STAR_TEXT, EguiTextCommandSurfaceRoot,
    EguiTextCommandSurfaceRootOutput, EvidenceSink, HitTestObservation,
    KucUnicodeColorGlyphEvidenceError, NativeFrameObservations, NativeObservationHashes,
    RgbaCropObservation, STAR_TEXT, checked_u32, crop_for_target, forwarding_error, require, trace,
};

pub(super) fn crop_observations(
    output: &EguiTextCommandSurfaceRootOutput,
) -> Result<(Vec<HitTestObservation>, RgbaCropObservation), KucUnicodeColorGlyphEvidenceError> {
    let raster = &output.evidence_text.raster;
    let texture = output.evidence_text.record.texture_bounds;
    let (star, star_hit) = crop_for_target(output, raster, texture, STAR_TEXT, STAR_TEXT)?;
    let (control, control_hit) = crop_for_target(
        output,
        raster,
        texture,
        CONTROL_STAR_TEXT,
        CONTROL_STAR_TEXT,
    )?;
    let hit_tests = vec![star_hit, control_hit];
    let rgba_crop = RgbaCropObservation {
        width: star.bounds.width,
        height: star.bounds.height,
        pixels: star.pixels.clone(),
        control_width: control.bounds.width,
        control_height: control.bounds.height,
        control_pixels: control.pixels.clone(),
        has_colored_pixels: false,
        rgba_sha256: String::new(),
        control_rgba_sha256: String::new(),
    }
    .seal()
    .map_err(super::super::root_trace)?;
    Ok((hit_tests, rgba_crop))
}

pub(super) fn accesskit_observation(
    update: &egui::accesskit::TreeUpdate,
) -> Result<AccessKitObservation, KucUnicodeColorGlyphEvidenceError> {
    let nodes = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
        .collect::<Vec<_>>();
    let [(id, node)] = nodes.as_slice() else {
        return Err(KucUnicodeColorGlyphEvidenceError::MissingAccessKitNode);
    };
    let node_bounds = require(node.bounds(), "native AccessKit bounds missing")?;
    let value = require(node.value(), "native AccessKit text missing")?;
    Ok(AccessKitObservation {
        role: format!("{:?}", node.role()),
        value: value.to_owned(),
        node_id: id.0,
        bounds: Bounds {
            x: node_bounds.x0.max(0.0) as u32,
            y: node_bounds.y0.max(0.0) as u32,
            width: (node_bounds.x1 - node_bounds.x0).max(0.0) as u32,
            height: (node_bounds.y1 - node_bounds.y0).max(0.0) as u32,
        },
    })
}

pub(super) fn committed_range(
    output: &EguiTextCommandSurfaceRootOutput,
    commit: &str,
) -> Result<(u32, u32), KucUnicodeColorGlyphEvidenceError> {
    let raster = &output.evidence_text.raster;
    let committed_range_end = checked_u32(
        output.evidence_text.record.frame.caret,
        "committed range end overflow",
    )?;
    /* WHY: endがu32に収まることを検証済みで、checked_sub後のstartはend以下となる。 */
    let committed_range_start = output
        .evidence_text
        .record
        .frame
        .caret
        .checked_sub(commit.len())
        .ok_or_else(|| trace("committed range underflow"))? as u32;
    if raster
        .text
        .get(committed_range_start as usize..committed_range_end as usize)
        != Some(commit)
    {
        return Err(trace("committed range does not match commit"));
    }
    Ok((committed_range_start, committed_range_end))
}

pub(super) fn observation_hashes(
    root: &EguiTextCommandSurfaceRoot,
    output: &EguiTextCommandSurfaceRootOutput,
    frame_observations: &NativeFrameObservations,
) -> Result<NativeObservationHashes, KucUnicodeColorGlyphEvidenceError> {
    let frame = output.frame();
    let (measurement_sha256, caret_sha256, hit_test_sha256, accesskit_sha256) = frame_observations
        .observation_hashes()
        .map_err(super::super::root_trace)?;
    let face = root.evidence_catalog().emoji_face();
    let file_hash = require(face.raw_file_sha256, "native loaded font hash missing")?;
    let receipt = output
        .events()
        .forward_once(&mut EvidenceSink)
        .map_err(forwarding_error)?;
    let hashes = NativeObservationHashes {
        measurement_sha256,
        caret_sha256,
        hit_test_sha256,
        accesskit_sha256,
        frame_sha256: frame.record_hash().to_owned(),
        root_sha256: frame.rgba_hash().to_owned(),
        receipt_sha256: receipt.correlation_fingerprint().to_owned(),
        font_file_sha256: file_hash.to_hex(),
        font_catalog_sha256: root.evidence_catalog().fingerprint().to_hex(),
        root_id: frame_observations.root_id.clone(),
        frame_id: frame_observations.frame_id.clone(),
    };
    Ok(hashes)
}
