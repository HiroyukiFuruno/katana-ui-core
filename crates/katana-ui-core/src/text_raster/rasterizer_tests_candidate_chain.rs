use super::*;

pub(super) fn assert_proportional_candidate_source(
    rasterizer: &PlatformTextRasterizer,
    installed_family: &str,
    candidate: &Path,
) {
    let selected_family = rasterizer
        .text_faces
        .proportional()
        .expect("first candidate alias")
        .to_owned();
    assert_ne!(selected_family, installed_family);
    assert_eq!(
        first_shaped_font_source(
            rasterizer,
            PlatformTextFaceSelection::FirstCandidate,
            &selected_family,
        )
        .expect("first candidate must shape"),
        candidate
    );
}

pub(super) fn assert_monospace_candidate_source(
    rasterizer: &PlatformTextRasterizer,
    candidate: &Path,
) {
    let family = rasterizer
        .text_faces
        .monospace()
        .expect("first candidate monospace alias");
    assert_eq!(
        first_shaped_font_source(
            rasterizer,
            PlatformTextFaceSelection::FirstCandidate,
            family
        )
        .expect("first candidate must shape"),
        candidate
    );
}

#[test]
fn unresolved_candidate_selection_keeps_generic_fallback_faces()
-> Result<(), Box<dyn std::error::Error>> {
    let missing = missing_font_path();
    let config = PlatformTextRasterConfig {
        proportional_candidates: vec![missing.clone()],
        monospace_candidates: vec![missing],
        emoji_candidates: Vec::new(),
        emoji_candidate_sha256: Vec::new(),
        cache_capacity: 4,
    };
    for face_selection in [
        PlatformTextFaceSelection::FirstCandidate,
        PlatformTextFaceSelection::CandidateChain,
        PlatformTextFaceSelection::System,
    ] {
        let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
        let mut rasterizer = match face_selection {
            PlatformTextFaceSelection::CandidateChain => {
                build_candidate_chain_rasterizer(catalog, config.clone())
                    .expect("candidate chain catalog policy must match")
            }
            PlatformTextFaceSelection::FirstCandidate => {
                PlatformTextRasterizer::with_catalog_and_face_selection(
                    catalog,
                    config.clone(),
                    face_selection,
                )
                .expect("first candidate catalog policy must match")
            }
            PlatformTextFaceSelection::System => {
                PlatformTextRasterizer::with_catalog_and_face_selection(
                    catalog,
                    config.clone(),
                    face_selection,
                )
                .expect("system catalog policy must match")
            }
        };
        assert_eq!(rasterizer.text_faces, ResolvedTextFaces::default());
        let raster = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
            "System fallback",
            font(FontFamily::Proportional),
            TEXT_COLOR,
        ))?;
        assert!(raster.width > 0 && raster.height > 0);
    }
    Ok(())
}

#[path = "rasterizer_tests_candidate_chain/candidate_chain_candidates.rs"]
mod candidate_chain_candidates;
use candidate_chain_candidates::build_candidate_chain_rasterizer;
