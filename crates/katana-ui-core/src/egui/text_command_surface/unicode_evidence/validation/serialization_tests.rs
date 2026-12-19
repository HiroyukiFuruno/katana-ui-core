use super::super::super::model::{
    KucAccessKitNodeArtifact, KucBounds, KucCaretArtifact, KucCaretObservation,
    KucColorEmojiFaceArtifact, KucImeArtifact, KucImeTraceEvidence, KucRgbaCropArtifact,
    KucRgbaCropEvidence, KucUnicodeColorGlyphEvidence, KucUnicodeColorGlyphEvidenceProfileArtifact,
};

use super::super::catalog;

use super::*;

use crate::render_model::UiRect;

use crate::text_raster::{
    PlatformColorEmojiAvailability, PlatformColorEmojiError, PlatformColorEmojiFaceRecord,
    PlatformColorEmojiUnavailableReason, PlatformEmojiFontCandidate, PlatformFontCatalogPolicy,
    PlatformFontProfile, PlatformFontSha256,
};

use std::path::PathBuf;

use std::{collections::BTreeMap, error::Error};

const PREEDIT_SURROGATE_SEQUENCE: [u32; 2] = [0xD83D, 0xDE00];

const COMMIT_SURROGATE_SEQUENCE: [u32; 2] = [0xD83D, 0xDE01];

const CANONICAL_NODE_SIZE: u32 = 10;

#[path = "serialization_tests/json_artifact_route.rs"]
mod json_artifact_route;
use json_artifact_route::{json_route_artifact, stable_hash_artifact};

#[path = "serialization_tests/catalog_hash_face.rs"]
mod catalog_hash_face;
