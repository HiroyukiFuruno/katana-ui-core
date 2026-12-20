use super::{
    ConsumerArtifactEvidence, ConsumerArtifactPlanError, GenericInteractionClass, SCHEMA_VERSION,
};

use crate::egui::text_command_surface::EguiTextCommandSurfaceRootFactoryError;

use crate::egui::{FullRootArtifact, OpaqueRootArtifactReceiptWriter};

use image::GenericImageView;

use sha2::{Digest, Sha256};

use std::path::Path;

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ISSUED_PLAN_IDENTITY: AtomicU64 = AtomicU64::new(1);

const STAGE_WIDTH: f32 = 1280.0;

const STAGE_HEIGHT: f32 = 720.0;

const RESIZED_STAGE_WIDTH: f32 = 900.0;

const RESIZED_STAGE_HEIGHT: f32 = 520.0;

#[derive(serde::Serialize)]
struct ConsumerArtifactManifest<'a> {
    schema: &'static str,
    schema_version: u16,
    stage_id: &'a str,
    leaf_id: &'a str,
    root_revision: u64,
    png_sha256: &'a str,
    pixel_hash: &'a str,
    root_record_hash: &'a str,
    accesskit_snapshot_hash: &'a str,
    unicode_evidence_hash: &'a str,
    unicode_evidence_payload_sha256: String,
    unicode_evidence_file: &'a str,
    forwarding_receipt_fingerprint: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    diagnostics_scope_identity: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clipboard_operation: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clipboard_document_changed: Option<bool>,
}

type ManifestSerializer =
    for<'a> fn(&'a ConsumerArtifactManifest<'a>) -> Result<Vec<u8>, serde_json::Error>;

type ManifestWriter = fn(&Path, &[u8]) -> std::io::Result<()>;

pub(super) fn map_root_error(
    error: EguiTextCommandSurfaceRootFactoryError,
) -> ConsumerArtifactPlanError {
    match error {
        EguiTextCommandSurfaceRootFactoryError::IdentityChanged
        | EguiTextCommandSurfaceRootFactoryError::StaleRevision { .. }
        | EguiTextCommandSurfaceRootFactoryError::RevisionConflict { .. } => {
            ConsumerArtifactPlanError::TokenRootMismatch
        }
        other => ConsumerArtifactPlanError::Root(other.to_string()),
    }
}

pub(super) fn raw_input(class: GenericInteractionClass) -> egui::RawInput {
    let events = match class {
        GenericInteractionClass::TextInput => vec![egui::Event::Text("日本語⭐️".to_owned())],
        GenericInteractionClass::ImeCommit => vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "日本語⭐️".to_owned(),
        ))],
        /* WHY: KUC resolves physical interaction coordinates from the retained root's locator. */
        GenericInteractionClass::Selection
        | GenericInteractionClass::ToolbarActivation
        | GenericInteractionClass::FloatingToolbar
        | GenericInteractionClass::ContextMenu => Vec::new(),
        GenericInteractionClass::Scroll => vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 24.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        }],
        GenericInteractionClass::Search
        | GenericInteractionClass::DiagnosticsScopeActivation
        | GenericInteractionClass::AccessibilityActivation => Vec::new(),
        GenericInteractionClass::ViewportResize | GenericInteractionClass::Clipboard => Vec::new(),
    };
    let size = if matches!(class, GenericInteractionClass::ViewportResize) {
        egui::vec2(RESIZED_STAGE_WIDTH, RESIZED_STAGE_HEIGHT)
    } else {
        egui::vec2(STAGE_WIDTH, STAGE_HEIGHT)
    };
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        events,
        ..egui::RawInput::default()
    }
}

pub(super) fn validate_decoded_png(
    artifact: &FullRootArtifact,
) -> Result<(), ConsumerArtifactPlanError> {
    let bytes = std::fs::read(artifact.png_path())
        .map_err(|_| ConsumerArtifactPlanError::InvalidPng(artifact.png_path().to_path_buf()))?;
    let image = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|_| ConsumerArtifactPlanError::InvalidPng(artifact.png_path().to_path_buf()))?;
    if image.dimensions() != (artifact.width(), artifact.height()) {
        return Err(ConsumerArtifactPlanError::InvalidPng(
            artifact.png_path().to_path_buf(),
        ));
    }
    Ok(())
}

pub(super) fn next_issued_plan_identity() -> u64 {
    NEXT_ISSUED_PLAN_IDENTITY.fetch_add(1, Ordering::Relaxed)
}

#[path = "support/manifest_write_bytes.rs"]
mod manifest_write_bytes;
pub(super) use manifest_write_bytes::{
    cleanup_stage_output, json_bytes, preflight_output, sha256, write_manifest,
    write_stage_artifact,
};
#[cfg(test)]
pub(super) use manifest_write_bytes::{
    write_manifest_with_forced_serialization_failure, write_manifest_with_forced_write_failure,
};
