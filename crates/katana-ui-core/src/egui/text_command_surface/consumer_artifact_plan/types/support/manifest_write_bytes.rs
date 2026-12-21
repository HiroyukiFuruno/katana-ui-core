use super::{
    ConsumerArtifactEvidence, ConsumerArtifactManifest, ConsumerArtifactPlanError, Digest,
    ManifestSerializer, ManifestWriter, OpaqueRootArtifactReceiptWriter, Path, SCHEMA_VERSION,
    Sha256,
};

pub(super) fn serialize_manifest<'a>(
    manifest: &'a ConsumerArtifactManifest<'a>,
) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(manifest)
}

pub(super) fn write_manifest_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

pub(in super::super) fn preflight_output(
    output_dir: &Path,
    stage_id: &str,
) -> Result<(), ConsumerArtifactPlanError> {
    for suffix in [
        ".png",
        ".manifest.json",
        ".consumer-artifact.json",
        ".unicode-evidence.json",
    ] {
        let path = output_dir.join(format!("{stage_id}{suffix}"));
        if path.exists() {
            return Err(ConsumerArtifactPlanError::ExistingMedia(path));
        }
    }
    Ok(())
}

pub(in super::super) fn cleanup_stage_output(
    output_dir: &Path,
    stage_id: &str,
) -> Result<(), ConsumerArtifactPlanError> {
    for suffix in [
        ".png",
        ".manifest.json",
        ".consumer-artifact.json",
        ".unicode-evidence.json",
    ] {
        let path = output_dir.join(format!("{stage_id}{suffix}"));
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
        }
    }
    Ok(())
}

pub(in super::super) fn write_manifest(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(
        output_dir,
        evidence,
        serialize_manifest,
        write_manifest_bytes,
    )
}

pub(super) fn write_manifest_with_dependencies(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
    serializer: ManifestSerializer,
    writer: ManifestWriter,
) -> Result<(), ConsumerArtifactPlanError> {
    let unicode_evidence_file = format!("{}.unicode-evidence.json", evidence.stage_id);
    let unicode_evidence_path = output_dir.join(&unicode_evidence_file);
    if unicode_evidence_path.exists() {
        return Err(ConsumerArtifactPlanError::ExistingMedia(
            unicode_evidence_path,
        ));
    }
    std::fs::write(&unicode_evidence_path, evidence.unicode_evidence_json())
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
    let manifest = ConsumerArtifactManifest {
        schema: "kuc.consumer-full-editor-artifact.v1",
        schema_version: SCHEMA_VERSION,
        stage_id: &evidence.stage_id,
        leaf_id: evidence.leaf.as_str(),
        root_revision: evidence.root_revision,
        png_sha256: &evidence.png_sha256,
        pixel_hash: &evidence.pixel_hash,
        root_record_hash: &evidence.root_record_hash,
        accesskit_snapshot_hash: &evidence.accesskit_snapshot_hash,
        unicode_evidence_hash: &evidence.unicode_evidence_hash,
        unicode_evidence_payload_sha256: sha256(evidence.unicode_evidence_json()),
        unicode_evidence_file: &unicode_evidence_file,
        forwarding_receipt_fingerprint: &evidence.receipt.fingerprint,
        diagnostics_scope_identity: evidence.diagnostics_scope_identity(),
        clipboard_operation: evidence
            .clipboard_receipt()
            .map(|receipt| receipt.operation().as_str()),
        clipboard_document_changed: evidence
            .clipboard_receipt()
            .map(|receipt| receipt.document_changed()),
    };
    let bytes = serializer(&manifest)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))?;
    let path = output_dir.join(format!("{}.consumer-artifact.json", evidence.stage_id));
    if path.exists() {
        return Err(ConsumerArtifactPlanError::ExistingMedia(path));
    }
    writer(&path, &bytes).map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}

#[cfg(test)]
pub(in super::super) fn write_manifest_with_forced_serialization_failure(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(
        output_dir,
        evidence,
        |_| {
            Err(serde_json::Error::io(std::io::Error::other(
                "intentional serialization failure",
            )))
        },
        write_manifest_bytes,
    )
}

#[cfg(test)]
pub(in super::super) fn write_manifest_with_forced_write_failure(
    output_dir: &Path,
    evidence: &ConsumerArtifactEvidence,
) -> Result<(), ConsumerArtifactPlanError> {
    write_manifest_with_dependencies(output_dir, evidence, serialize_manifest, |_, _| {
        Err(std::io::Error::other("intentional manifest write failure"))
    })
}

pub(in super::super) fn json_bytes<T: serde::Serialize>(
    value: &T,
) -> Result<Vec<u8>, ConsumerArtifactPlanError> {
    serde_json::to_vec(value)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}

pub(in super::super) fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(in super::super) fn write_stage_artifact(
    frame: &crate::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
    output_dir: &Path,
    stage_id: &str,
) -> Result<crate::egui::OpaqueRootArtifactReceipt, ConsumerArtifactPlanError> {
    OpaqueRootArtifactReceiptWriter::new()
        .write(frame, output_dir, stage_id)
        .map_err(|error| ConsumerArtifactPlanError::Artifact(error.to_string()))
}
