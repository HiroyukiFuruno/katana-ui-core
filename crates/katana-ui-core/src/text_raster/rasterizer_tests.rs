use super::*;

use crate::text_raster::{
    PlatformFontCatalog, PlatformTextFaceSelection, PlatformTextRasterConfig,
    PlatformTextRasterRequest,
};

use crate::theme::{FontFamily, FontToken};

use cosmic_text::{
    Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Style,
    fontdb::{Database, Source},
};

use std::collections::HashSet;

use std::fs;

use std::io;

use std::path::{Path, PathBuf};

use std::sync::Arc;

use std::sync::atomic::{AtomicU64, Ordering};

const TEXT_COLOR: [u8; 4] = [245, 245, 245, 255];

const TEST_FONT_SIZE_PX: f32 = 18.0;

const TEST_FONT_WEIGHT: u16 = 400;

const SOURCE_IDENTITY_TEXT: &str = "Candidate source";

static NEXT_TEST_PATH: AtomicU64 = AtomicU64::new(0);

#[path = "rasterizer_tests_candidate_chain.rs"]
mod candidate_chain;

#[path = "rasterizer_tests_line_metrics.rs"]
mod line_metrics;

fn candidate_chain_config_for_faces(
    proportional_candidates: Vec<PathBuf>,
    monospace_candidates: Vec<PathBuf>,
) -> PlatformTextRasterConfig {
    PlatformTextRasterConfig {
        proportional_candidates,
        monospace_candidates,
        emoji_candidates: Vec::new(),
        emoji_candidate_sha256: Vec::new(),
        cache_capacity: 4,
    }
}

#[test]
fn first_candidate_selection_reaches_regular_and_monospace_rasterization()
-> Result<(), Box<dyn std::error::Error>> {
    let (candidate, family) = installed_font_candidate()?;
    let config = first_candidate_config(candidate);
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
    let resolved_faces = catalog.regular_font_faces();
    let mut rasterizer = PlatformTextRasterizer::with_catalog_and_face_selection(
        catalog,
        config,
        PlatformTextFaceSelection::FirstCandidate,
    )?;

    assert_eq!(
        resolved_faces
            .proportional
            .first()
            .map(|face| face.family.as_str()),
        Some(family.as_str())
    );
    assert_eq!(
        resolved_faces
            .monospace
            .first()
            .map(|face| face.family.as_str()),
        Some(family.as_str())
    );

    let regular = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
        "Regular candidate",
        font(FontFamily::Proportional),
        TEXT_COLOR,
    ))?;
    let monospace = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
        "Monospace candidate",
        font(FontFamily::Monospace),
        TEXT_COLOR,
    ))?;

    assert!(regular.width > 0 && regular.height > 0);
    assert!(monospace.width > 0 && monospace.height > 0);
    assert!(!regular.rgba_pixels.is_empty());
    assert!(!monospace.rgba_pixels.is_empty());
    Ok(())
}

#[test]
fn first_candidate_selection_preserves_the_candidate_source_through_shaping()
-> Result<(), Box<dyn std::error::Error>> {
    let (source, family) = installed_font_candidate()?;
    let proportional_candidate = copy_font_candidate(&source)?;
    let monospace_candidate = copy_font_candidate(&source)?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let config = first_candidate_config_for_faces(
            proportional_candidate.clone(),
            monospace_candidate.clone(),
        );
        let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
        let mut rasterizer = PlatformTextRasterizer::with_catalog_and_face_selection(
            catalog,
            config,
            PlatformTextFaceSelection::FirstCandidate,
        )?;

        let raster = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
            "Candidate source",
            font(FontFamily::Proportional),
            TEXT_COLOR,
        ))?;
        assert!(raster.width > 0 && raster.height > 0);
        candidate_chain::assert_proportional_candidate_source(
            &rasterizer,
            &family,
            &proportional_candidate,
        );

        let monospace_raster = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
            "Candidate source",
            font(FontFamily::Monospace),
            TEXT_COLOR,
        ))?;
        assert!(monospace_raster.width > 0 && monospace_raster.height > 0);
        candidate_chain::assert_monospace_candidate_source(&rasterizer, &monospace_candidate);
        Ok(())
    })();
    let _ = fs::remove_file(proportional_candidate);
    let _ = fs::remove_file(monospace_candidate);
    result
}

#[path = "rasterizer_tests/candidate_font_first_tests.rs"]
mod candidate_font_first;
use candidate_font_first::{
    candidate_chain_alias_sources, copy_font_candidate, first_candidate_config,
    first_candidate_config_for_faces, first_shaped_font_source, font, installed_font_candidate,
    missing_font_path,
};
