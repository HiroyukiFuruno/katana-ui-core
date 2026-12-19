use crate::text_raster::PlatformFontSha256;

use cosmic_text::FontSystem;

use std::collections::HashMap;

use std::fs;

use std::path::{Path, PathBuf};

use std::sync::{Mutex, MutexGuard, OnceLock};

use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FileStamp {
    pub(super) identity: FileIdentity,
    length: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FileIdentity {
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    #[cfg(unix)]
    changed_seconds: i64,
    #[cfg(unix)]
    changed_nanoseconds: i64,
    #[cfg(windows)]
    volume_serial_number: u32,
    #[cfg(windows)]
    file_index: u64,
    #[cfg(not(any(unix, windows)))]
    created: Option<SystemTime>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CachedFileHash {
    stamp: FileStamp,
    hash: PlatformFontSha256,
}

pub(super) static FILE_HASH_CACHE: OnceLock<Mutex<HashMap<PathBuf, CachedFileHash>>> =
    OnceLock::new();

fn assign_selection_families(
    font_system: &FontSystem,
    faces: &mut super::PlatformRegularFontFaces,
) {
    let mut assigned = std::collections::HashSet::new();
    if !faces.proportional.is_empty() {
        let family = next_selection_family(font_system, "proportional", &mut assigned);
        for candidate in &mut faces.proportional {
            candidate.selection_family = family.clone();
        }
    }
    if !faces.monospace.is_empty() {
        let family = next_selection_family(font_system, "monospace", &mut assigned);
        for candidate in &mut faces.monospace {
            candidate.selection_family = family.clone();
        }
    }
}

fn next_selection_family(
    font_system: &FontSystem,
    role: &str,
    assigned: &mut std::collections::HashSet<String>,
) -> String {
    let mut ordinal = 0_u64;
    loop {
        let candidate = format!("__kuc_first_candidate_{role}_{ordinal}__");
        let exists_in_catalog = font_system
            .db()
            .faces()
            .any(|face| face.families.iter().any(|(family, _)| family == &candidate));
        if !exists_in_catalog && assigned.insert(candidate.clone()) {
            return candidate;
        }
        ordinal = ordinal.saturating_add(1);
    }
}

pub(super) fn family_from_loaded_file(
    font_system: &FontSystem,
    source_file_path: &Path,
    expected_family: &str,
) -> Option<String> {
    let families = font_system
        .db()
        .faces()
        .filter(|face| file_path_from_source(&face.source) == Some(source_file_path))
        .flat_map(|face| face.families.iter().map(|(family, _)| family.clone()))
        .collect::<Vec<_>>();
    families
        .iter()
        .find(|family| family.as_str() == expected_family)
        .cloned()
        .or_else(|| families.into_iter().next())
}

pub(super) fn file_path_from_source(
    source: &cosmic_text::fontdb::Source,
) -> Option<&std::path::Path> {
    match source {
        cosmic_text::fontdb::Source::File(path)
        | cosmic_text::fontdb::Source::SharedFile(path, _) => Some(path),
        cosmic_text::fontdb::Source::Binary(_) => None,
    }
}

#[cfg(test)]
#[path = "catalog_cache_tests.rs"]
mod tests;

#[path = "catalog_cache/file_candidates_loaded.rs"]
mod file_candidates_loaded;
#[cfg(test)]
pub(super) use file_candidates_loaded::file_stamp;
#[cfg(test)]
use file_candidates_loaded::lock_or_recover;
pub(super) use file_candidates_loaded::{load_regular_candidates, read_cached_file_hash};
