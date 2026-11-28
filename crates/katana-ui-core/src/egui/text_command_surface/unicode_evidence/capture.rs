use super::constants::{IME_COMMIT_TEXT, INITIAL_TEXT};
use super::crop_observation;
use super::model::{
    KucCaretObservation, KucUnicodeColorGlyphEvidence, KucUnicodeColorGlyphEvidenceInput,
    KucUnicodeColorGlyphEvidenceOptions,
};
#[path = "capture/sampling.rs"]
mod sampling;
#[path = "capture/trace.rs"]
mod trace;
use super::surface;
use super::types::KucUnicodeColorGlyphEvidenceError;
use crate::egui::text_command_surface::{EguiTextCommandSurface, EguiTextCommandSurfaceRoot};
use crate::text_raster::{
    PlatformColorEmojiAvailability, PlatformFontCatalog, PlatformFontCatalogPolicy,
    PlatformTextRasterResources,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct KucUnicodeColorGlyphEvidenceCapture;

impl KucUnicodeColorGlyphEvidenceCapture {
    pub fn capture(
        options: KucUnicodeColorGlyphEvidenceOptions,
    ) -> Result<KucUnicodeColorGlyphEvidence, KucUnicodeColorGlyphEvidenceError> {
        let policy = options.config.catalog_policy();
        let style = surface::trace_style();
        let mut root = EguiTextCommandSurfaceRoot::with_text_raster_resources(
            options.root_identity,
            EguiTextCommandSurface::new(surface::evidence_surface()),
            PlatformTextRasterResources::new(options.config.clone()),
        );
        let context = egui::Context::default();
        ensure_face_is_resolved_and_pinned(root.evidence_catalog(), &policy)?;
        let (preedit, committed) = trace::run_input_trace(&context, &mut root, &style)?;
        ensure_non_empty_composite(&committed.output.evidence_composite.rgba_pixels)?;

        let final_text = format!("{INITIAL_TEXT}{IME_COMMIT_TEXT}");
        let sampling::GlyphSamples {
            star_crop,
            control_crop,
            hit_tests,
        } = sampling::sample_glyphs(&committed, &final_text)?;
        let accesskit_text_input = extract_accesskit_text_input(&committed.accesskit_update)?;
        let final_frame = committed.output.frame();
        let input = KucUnicodeColorGlyphEvidenceInput {
            profile: policy.platform_profile,
            catalog_policy: policy,
            face: root.evidence_catalog().emoji_face().clone(),
            final_text,
            ime: trace::ime_observation(&preedit, &committed),
            caret: KucCaretObservation::from_ui_rect(
                committed.output.evidence_text.record.frame.selection.caret,
            ),
            hit_tests,
            star_crop,
            control_crop,
            accesskit_text_input: Some(accesskit_text_input),
            accesskit_text_snapshot_hash: final_frame.accessibility().snapshot_hash().to_string(),
            root_frame_hash: final_frame.record_hash().to_string(),
            root_record_hash: final_frame.record_hash().to_string(),
            root_rgba_hash: final_frame.rgba_hash().to_string(),
        };
        super::validation::KucUnicodeColorGlyphEvidenceBuilder::build(input)
    }
}

fn extract_accesskit_text_input(
    update: &egui::accesskit::TreeUpdate,
) -> Result<super::model::KucAccessKitNodeObservation, KucUnicodeColorGlyphEvidenceError> {
    let nodes = update
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MultilineTextInput)
        .collect::<Vec<_>>();
    let [(node_id, node)] = nodes.as_slice() else {
        return Err(KucUnicodeColorGlyphEvidenceError::MissingAccessKitNode);
    };
    let value = node
        .value()
        .ok_or(KucUnicodeColorGlyphEvidenceError::InvalidAccessKitNode {
            reason: "multiline text input value is missing",
        })?;
    let bounds = node
        .bounds()
        .ok_or(KucUnicodeColorGlyphEvidenceError::InvalidAccessKitNode {
            reason: "multiline text input bounds are missing",
        })?;
    let width = (bounds.x1 - bounds.x0).max(0.0) as u32;
    let height = (bounds.y1 - bounds.y0).max(0.0) as u32;
    Ok(super::model::KucAccessKitNodeObservation {
        node_id: format!("{node_id:?}"),
        role: format!("{:?}", node.role()),
        scalar_sequence: value.chars().map(u32::from).collect(),
        value: value.to_string(),
        bounds: super::model::KucBounds::new(
            bounds.x0.max(0.0) as u32,
            bounds.y0.max(0.0) as u32,
            width,
            height,
        ),
    })
}

fn required_range(
    text: &str,
    target: &str,
) -> Result<(usize, usize), KucUnicodeColorGlyphEvidenceError> {
    crop_observation::find_range(text, target).ok_or_else(|| {
        KucUnicodeColorGlyphEvidenceError::RootTrace(format!("{target} range missing"))
    })
}

fn ensure_non_empty_composite(rgba_pixels: &[u8]) -> Result<(), KucUnicodeColorGlyphEvidenceError> {
    if rgba_pixels.is_empty() {
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(
            "retained root produced an empty RGBA composite".to_string(),
        ))
    } else {
        Ok(())
    }
}

fn ensure_face_is_resolved_and_pinned(
    catalog: &PlatformFontCatalog,
    policy: &PlatformFontCatalogPolicy,
) -> Result<(), KucUnicodeColorGlyphEvidenceError> {
    let face = catalog.emoji_face();
    match &face.availability {
        PlatformColorEmojiAvailability::Resolved => {}
        PlatformColorEmojiAvailability::Unavailable(_) => {
            return Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnavailable {
                face: Box::new(face.clone()),
            });
        }
        PlatformColorEmojiAvailability::Error(_) => {
            return Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiFaceError {
                face: Box::new(face.clone()),
            });
        }
    }
    let pinned = face
        .source_file_path
        .as_ref()
        .zip(face.raw_file_sha256)
        .is_some_and(|(path, hash)| {
            policy.emoji_candidates.iter().any(|candidate| {
                candidate.source_file_path == *path
                    && candidate.expected_raw_file_sha256 == Some(hash)
            })
        });
    if pinned {
        Ok(())
    } else {
        Err(KucUnicodeColorGlyphEvidenceError::ColorEmojiUnpinned {
            profile_id: policy.platform_profile.as_str().to_string(),
        })
    }
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
