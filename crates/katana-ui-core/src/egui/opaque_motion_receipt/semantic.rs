use crate::egui::text_command_surface::accesskit_projection::AccessKitTextInputNode;
use crate::egui::text_command_surface::{
    CONTROL_STAR_TEXT, EguiTextCommandSurfaceHostRootFrame, IME_PREEDIT_TEXT, STAR_TEXT,
};

const MOTION_IME_COMMIT_TEXT: &str = "入力";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MotionFrameSemanticEvidence {
    pub(crate) root_record_hash: String,
    pub(crate) star_scalar_sequence: Vec<u32>,
    pub(crate) star_chromatic_pixel_count: usize,
    pub(crate) control_star_chromatic_pixel_count: usize,
    pub(crate) star_hit_test_seen: bool,
    pub(crate) ime_preedit_event_seen: bool,
    pub(crate) ime_commit_event_seen: bool,
    pub(crate) expected_accesskit_text_input_value: String,
    pub(crate) accesskit_text_input_nodes: Vec<AccessKitTextInputNode>,
    pub(crate) accesskit_snapshot_hash: String,
}

pub(super) fn motion_semantics(
    frame: &EguiTextCommandSurfaceHostRootFrame,
) -> MotionFrameSemanticEvidence {
    let output = frame.artifact_output();
    let raster = &output.evidence_text.raster;
    let star = grapheme(raster, STAR_TEXT);
    let control_star = grapheme(raster, CONTROL_STAR_TEXT);
    let star_chromatic_pixel_count = chromatic_pixel_count(raster, star);
    let control_star_chromatic_pixel_count = chromatic_pixel_count(raster, control_star);
    let star_hit_test_seen = star_hit_test_seen(raster, star);
    let (ime_preedit_event_seen, ime_commit_event_seen) =
        ime_events_seen(&output.evidence_text.events);

    MotionFrameSemanticEvidence {
        root_record_hash: frame.record().record_hash().to_owned(),
        star_scalar_sequence: star
            .map(|_| STAR_TEXT.chars().map(u32::from).collect())
            .unwrap_or_default(),
        star_chromatic_pixel_count,
        control_star_chromatic_pixel_count,
        star_hit_test_seen,
        ime_preedit_event_seen,
        ime_commit_event_seen,
        expected_accesskit_text_input_value: raster.text.clone(),
        accesskit_snapshot_hash: match output.accesskit_text_input_nodes.as_slice() {
            [node] => node.snapshot_hash(),
            _ => String::new(),
        },
        accesskit_text_input_nodes: output.accesskit_text_input_nodes.clone(),
    }
}

fn grapheme<'a>(
    raster: &'a crate::text_raster::PlatformTextRaster,
    text: &str,
) -> Option<&'a crate::text_raster::PlatformTextGraphemeBounds> {
    raster
        .grapheme_bounds
        .iter()
        .find(|bounds| raster.text.get(bounds.byte_start..bounds.byte_end) == Some(text))
}

fn chromatic_pixel_count(
    raster: &crate::text_raster::PlatformTextRaster,
    bounds: Option<&crate::text_raster::PlatformTextGraphemeBounds>,
) -> usize {
    bounds
        .and_then(|value| raster.grapheme_crop(value, 1.0))
        .map_or(0, |crop| crop.chromatic_pixel_count())
}

fn star_hit_test_seen(
    raster: &crate::text_raster::PlatformTextRaster,
    star: Option<&crate::text_raster::PlatformTextGraphemeBounds>,
) -> bool {
    star.is_some_and(|bounds| {
        raster
            .hit_test(
                bounds.x + bounds.width / 2.0,
                bounds.y + bounds.height / 2.0,
            )
            .is_some_and(|hit| {
                hit.byte_start == bounds.byte_start && hit.byte_end == bounds.byte_end
            })
    })
}

fn ime_events_seen(events: &[crate::text_surface::TextSurfaceEvent]) -> (bool, bool) {
    let preedit = events.iter().any(|event| matches!(event,
        crate::text_surface::TextSurfaceEvent::TextArea(crate::atom::TextAreaEvent::ImeComposition(value))
        if value.preedit == IME_PREEDIT_TEXT));
    let commit = events.iter().any(|event| matches!(event,
        crate::text_surface::TextSurfaceEvent::TextArea(crate::atom::TextAreaEvent::ImeCommit(value))
        if value == MOTION_IME_COMMIT_TEXT));
    (preedit, commit)
}
