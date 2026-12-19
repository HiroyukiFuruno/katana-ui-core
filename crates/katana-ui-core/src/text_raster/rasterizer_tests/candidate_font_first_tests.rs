use super::*;

pub(super) fn installed_font_candidate() -> io::Result<(PathBuf, String)> {
    let mut candidate_paths = HashSet::new();
    let (path, family) = FontSystem::new()
        .db()
        .faces()
        .filter_map(|face| match &face.source {
            Source::File(path) => candidate_paths.insert(path.clone()).then(|| path.clone()),
            _ => None,
        })
        .find_map(loaded_candidate_with_identity_text)
        .ok_or_else(|| io::Error::other("a Latin-capable file-backed system font is required"))?;
    Ok((path, family))
}

pub(super) fn loaded_candidate_with_identity_text(path: PathBuf) -> Option<(PathBuf, String)> {
    let mut database = Database::new();
    database.load_font_file(&path).ok()?;
    let mut font_system = FontSystem::new_with_locale_and_db(String::new(), database);
    let (face_id, weight, style, family) = font_system.db().faces().next().and_then(|face| {
        face.families
            .first()
            .map(|(family, _)| (face.id, face.weight, face.style, family.clone()))
    })?;
    if weight.0 != TEST_FONT_WEIGHT || style != Style::Normal {
        return None;
    }
    font_system
        .get_font(face_id, weight)
        .is_some_and(|font| {
            SOURCE_IDENTITY_TEXT
                .chars()
                .all(|character| font.as_swash().charmap().map(character) != 0)
        })
        .then_some((path, family))
}

pub(super) fn missing_font_path() -> PathBuf {
    let serial = NEXT_TEST_PATH.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "kuc-first-candidate-{serial}-{}.ttf",
        std::process::id()
    ))
}

pub(super) fn font(family: FontFamily) -> FontToken {
    FontToken {
        name: "candidate-selection".to_owned(),
        family,
        size: TEST_FONT_SIZE_PX,
        weight: TEST_FONT_WEIGHT,
    }
}

pub(super) fn first_candidate_config(candidate: PathBuf) -> PlatformTextRasterConfig {
    first_candidate_config_for_faces(candidate.clone(), candidate)
}

pub(super) fn first_candidate_config_for_faces(
    proportional_candidate: PathBuf,
    monospace_candidate: PathBuf,
) -> PlatformTextRasterConfig {
    let missing = missing_font_path();
    PlatformTextRasterConfig {
        proportional_candidates: vec![missing.clone(), proportional_candidate],
        monospace_candidates: vec![missing, monospace_candidate],
        emoji_candidates: Vec::new(),
        emoji_candidate_sha256: Vec::new(),
        cache_capacity: CAPACITY,
    }
}

pub(super) fn copy_font_candidate(source: &Path) -> io::Result<PathBuf> {
    let serial = NEXT_TEST_PATH.fetch_add(1, Ordering::Relaxed);
    let extension = source
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("ttf");
    let candidate = std::env::temp_dir().join(format!(
        "kuc-first-candidate-source-{serial}-{}.{}",
        std::process::id(),
        extension
    ));
    fs::copy(source, &candidate)?;
    Ok(candidate)
}

pub(super) fn source_path(source: &Source) -> Option<&Path> {
    match source {
        Source::File(path) | Source::SharedFile(path, _) => Some(path),
        Source::Binary(_) => None,
    }
}

pub(super) fn first_shaped_font_source(
    rasterizer: &PlatformTextRasterizer,
    face_selection: PlatformTextFaceSelection,
    family: &str,
) -> io::Result<PathBuf> {
    rasterizer
        .catalog()
        .with_font_system_for_face_selection(face_selection, |font_system| {
            let font_id = {
                let mut buffer = Buffer::new(font_system, Metrics::new(FONT_SIZE, FONT_SIZE));
                let mut buffer = buffer.borrow_with(font_system);
                buffer.set_size(Some(BUFFER_EXTENT), Some(BUFFER_EXTENT));
                buffer.set_rich_text(
                    [(
                        "Candidate source",
                        Attrs::new().family(Family::Name(family)),
                    )],
                    &Attrs::new(),
                    Shaping::Advanced,
                    None,
                );
                buffer
                    .layout_runs()
                    .flat_map(|run| run.glyphs.iter())
                    .map(|glyph| glyph.font_id)
                    .next()
                    .ok_or_else(|| io::Error::other("candidate text did not shape"))?
            };
            let face = font_system
                .db()
                .face(font_id)
                .ok_or_else(|| io::Error::other("shaped glyph face is unavailable"))?;
            source_path(&face.source)
                .map(Path::to_path_buf)
                .ok_or_else(|| io::Error::other("shaped glyph is not file-backed"))
        })
        .map_err(|error| io::Error::other(format!("{error:?}")))?
}

pub(super) fn candidate_chain_alias_sources(
    rasterizer: &PlatformTextRasterizer,
    family: &str,
) -> io::Result<Vec<PathBuf>> {
    rasterizer
        .catalog()
        .with_font_system_for_face_selection(PlatformTextFaceSelection::CandidateChain, |fs| {
            fs.db()
                .faces()
                .filter(|face| face.families.iter().any(|(name, _)| name == family))
                .filter_map(|face| source_path(&face.source).map(Path::to_path_buf))
                .collect::<Vec<_>>()
        })
        .map_err(|error| io::Error::other(format!("{error:?}")))
}

const CAPACITY: usize = 4;
const FONT_SIZE: f32 = 18.0;
const BUFFER_EXTENT: f32 = 1024.0;
