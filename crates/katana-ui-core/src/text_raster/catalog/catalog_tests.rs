use super::{PlatformFontCatalog, catalog_cache};

use crate::text_raster::{
    PlatformEmojiFontCandidate, PlatformEmojiFontLoadError, PlatformEmojiFontLoader,
    PlatformFontCatalogPolicy, PlatformFontProfile, PlatformFontSha256,
};

use cosmic_text::FontSystem;

use std::fs;

use std::io;

use std::path::{Path, PathBuf};

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_FILE: AtomicU64 = AtomicU64::new(0);

#[test]
fn regular_candidates_resolve_the_first_loaded_family() -> io::Result<()> {
    let candidate = installed_font_candidate()?;
    let expected_family = candidate.expected_family.clone();
    let policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::current(),
        vec![test_file(), candidate.source_file_path.clone()],
        Vec::new(),
        Vec::new(),
    );
    let catalog = PlatformFontCatalog::new(policy);

    assert_eq!(
        catalog
            .regular_font_faces()
            .proportional
            .first()
            .map(|face| face.family.as_str()),
        Some(expected_family.as_str())
    );
    assert_eq!(catalog.stats().candidate_load_attempts, 2);
    Ok(())
}

#[test]
fn regular_candidates_skip_existing_selection_family_names() -> io::Result<()> {
    let candidate = installed_font_candidate()?;
    let reserved_selection_family = "__kuc_first_candidate_proportional_0__";
    let mut font_system = FontSystem::new();
    let mut existing = font_system
        .db()
        .faces()
        .next()
        .cloned()
        .ok_or_else(|| io::Error::other("a system font face is required"))?;
    existing.id = cosmic_text::fontdb::ID::dummy();
    existing.families = existing
        .families
        .into_iter()
        .map(|(_, language)| (reserved_selection_family.to_owned(), language))
        .collect();
    font_system.db_mut().push_face_info(existing);
    let policy = PlatformFontCatalogPolicy::new(
        PlatformFontProfile::current(),
        vec![candidate.source_file_path],
        Vec::new(),
        Vec::new(),
    );

    let (_, faces) = catalog_cache::load_regular_candidates(&mut font_system, &policy);

    assert_eq!(
        faces
            .proportional
            .first()
            .map(|face| face.selection_family.as_str()),
        Some("__kuc_first_candidate_proportional_1__")
    );
    Ok(())
}

#[test]
fn system_loader_classifies_missing_and_invalid_font_files() -> io::Result<()> {
    let missing = test_file();
    let mut font_system = FontSystem::new();
    let mut loader = super::SystemEmojiFontLoader {
        font_system: &mut font_system,
        load_attempts: 0,
    };
    let error = loader
        .load(&PlatformEmojiFontCandidate::new(
            missing.clone(),
            "Missing family",
        ))
        .expect_err("missing font must fail");
    assert!(matches!(
        error,
        PlatformEmojiFontLoadError::Missing { source_file_path }
            if source_file_path == missing
    ));

    let unreadable = std::env::temp_dir();
    let error = loader
        .load(&PlatformEmojiFontCandidate::new(
            unreadable.clone(),
            "Directory is not a font",
        ))
        .expect_err("directory input must fail");
    assert!(matches!(
        error,
        PlatformEmojiFontLoadError::Io { source_file_path, .. }
            if source_file_path == unreadable
    ));

    let invalid = test_file();
    fs::write(&invalid, b"not a font")?;
    let error = loader
        .load(&PlatformEmojiFontCandidate::new(
            invalid.clone(),
            "Invalid family",
        ))
        .expect_err("invalid font must fail");
    assert!(matches!(
        error,
        PlatformEmojiFontLoadError::FaceNotFound { source_file_path }
            if source_file_path == invalid
    ));
    assert_eq!(loader.load_attempts, 3);
    fs::remove_file(invalid)?;

    assert_mapped_io_error();
    Ok(())
}

fn assert_mapped_io_error() {
    let mapped = super::font_file_load_error(
        &PlatformEmojiFontCandidate::new("mapped.font".into(), "Mapped family"),
        io::Error::other("mapped error"),
    );
    assert!(matches!(
        mapped,
        PlatformEmojiFontLoadError::Io { source_file_path, message }
            if source_file_path == Path::new("mapped.font") && message == "mapped error"
    ));
}

#[path = "catalog_tests/file_font_hash.rs"]
mod file_font_hash;
use file_font_hash::{installed_font_candidate, test_file};
