use super::*;

pub(super) fn build_candidate_chain_rasterizer(
    catalog: Arc<PlatformFontCatalog>,
    config: PlatformTextRasterConfig,
) -> Result<PlatformTextRasterizer, Box<dyn std::error::Error>> {
    Ok(PlatformTextRasterizer::with_catalog_and_face_selection(
        catalog,
        config,
        PlatformTextFaceSelection::CandidateChain,
    )?)
}

pub(super) fn shaped_candidate_source(
    rasterizer: &PlatformTextRasterizer,
    family: &str,
) -> io::Result<PathBuf> {
    first_shaped_font_source(
        rasterizer,
        PlatformTextFaceSelection::CandidateChain,
        family,
    )
}

#[test]
fn candidate_chain_keeps_copied_candidates_ordered_and_wraps_with_finite_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let (source, installed_family) = installed_font_candidate()?;
    let proportional_primary = copy_font_candidate(&source)?;
    let proportional_fallback = copy_font_candidate(&source)?;
    let monospace_primary = copy_font_candidate(&source)?;
    let monospace_fallback = copy_font_candidate(&source)?;
    let copied_paths = [
        proportional_primary.clone(),
        proportional_fallback.clone(),
        monospace_primary.clone(),
        monospace_fallback.clone(),
    ];
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let config = candidate_chain_config_for_faces(
            vec![proportional_primary.clone(), proportional_fallback.clone()],
            vec![monospace_primary.clone(), monospace_fallback],
        );
        let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
        let faces = catalog.regular_font_faces();
        assert_eq!(2, faces.proportional.len());
        assert_eq!(2, faces.monospace.len());
        let mut rasterizer = build_candidate_chain_rasterizer(catalog, config)
            .expect("candidate chain catalog policy must match");
        assert_candidate_chain_aliases(&rasterizer, &proportional_primary, &proportional_fallback)?;
        assert_proportional_candidate_source(&rasterizer, &installed_family, &proportional_primary);
        assert_monospace_candidate_source(&rasterizer, &monospace_primary);

        let mut request = PlatformTextRasterRequest::from_text(
            "Candidate chain must retain a finite wrapped layout.",
            font(FontFamily::Proportional),
            TEXT_COLOR,
        );
        request.max_width_px = Some(36.0);
        let raster = rasterizer.rasterize(&request)?;
        assert!(raster.width > 0 && raster.height > 0);
        assert!(raster.height as f32 > request.normalized_line_height());
        Ok(())
    })();
    remove_copied_candidates(copied_paths);
    result
}

pub(super) fn assert_candidate_chain_aliases(
    rasterizer: &PlatformTextRasterizer,
    primary: &Path,
    fallback: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let family = rasterizer
        .text_faces
        .proportional()
        .expect("candidate chain proportional alias");
    assert_eq!(
        candidate_chain_alias_sources(rasterizer, family)?,
        vec![primary.to_path_buf(), fallback.to_path_buf()]
    );
    assert_eq!(
        shaped_candidate_source(rasterizer, family).expect("candidate chain family must shape"),
        primary
    );
    Ok(())
}

pub(super) fn remove_copied_candidates(paths: impl IntoIterator<Item = PathBuf>) {
    for path in paths {
        let _ = fs::remove_file(path);
    }
}

#[test]
fn candidate_chain_skips_missing_leading_candidate_before_shaping()
-> Result<(), Box<dyn std::error::Error>> {
    let (source, _) = installed_font_candidate()?;
    let candidate = copy_font_candidate(&source)?;
    let missing = missing_font_path();
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let config = candidate_chain_config_for_faces(
            vec![missing.clone(), candidate.clone()],
            vec![candidate.clone()],
        );
        let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));
        let mut rasterizer = build_candidate_chain_rasterizer(catalog, config)
            .expect("candidate chain fallback must resolve");
        let raster = rasterizer.rasterize(&PlatformTextRasterRequest::from_text(
            SOURCE_IDENTITY_TEXT,
            font(FontFamily::Proportional),
            TEXT_COLOR,
        ))?;

        assert!(raster.width > 0 && raster.height > 0);
        let family = rasterizer
            .text_faces
            .proportional()
            .expect("candidate chain must resolve a valid fallback")
            .to_owned();
        assert_eq!(
            shaped_candidate_source(&rasterizer, &family)
                .expect("candidate chain fallback family must shape"),
            candidate
        );
        Ok(())
    })();
    let _ = fs::remove_file(candidate);
    result
}

#[test]
fn candidate_chain_helpers_cover_constructor_errors() -> Result<(), Box<dyn std::error::Error>> {
    let (source, _) = installed_font_candidate()?;
    let candidate = copy_font_candidate(&source)?;
    let config = candidate_chain_config_for_faces(vec![candidate.clone()], vec![candidate.clone()]);
    let catalog = Arc::new(PlatformFontCatalog::new(config.catalog_policy()));

    let mut mismatched_config = config.clone();
    mismatched_config
        .proportional_candidates
        .push(missing_font_path());
    assert!(build_candidate_chain_rasterizer(catalog.clone(), mismatched_config).is_err());

    let _ = fs::remove_file(candidate);
    Ok(())
}
