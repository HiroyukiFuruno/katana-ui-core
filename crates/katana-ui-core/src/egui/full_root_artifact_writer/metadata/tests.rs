use super::super::validation::sha256_hex;
use super::*;
use sha2::Digest;

#[test]
fn full_root_artifact_getters_reflect_input_metadata() {
    let artifact = FullRootArtifact::from_test_parts(
        "frame-000".to_owned(),
        "/tmp/art.png".into(),
        "/tmp/artifact.json".into(),
        2,
        3,
        "record".to_owned(),
        "pixels".to_owned(),
        "sha".to_owned(),
    );
    assert_eq!(artifact.stage_id(), "frame-000");
    assert_eq!(artifact.png_path(), std::path::Path::new("/tmp/art.png"));
    assert_eq!(
        artifact.manifest_path(),
        std::path::Path::new("/tmp/artifact.json")
    );
    assert_eq!(artifact.width(), 2);
    assert_eq!(artifact.height(), 3);
    assert_eq!(artifact.root_record_hash(), "record");
    assert_eq!(artifact.pixel_hash(), "pixels");
    assert_eq!(artifact.png_sha256(), "sha");
}

#[test]
fn full_root_artifact_error_messages_are_stable() {
    assert_stable_validation_error_messages();
    assert_stable_encoding_error_messages();
    assert_stable_filesystem_error_messages();
}

fn assert_stable_validation_error_messages() {
    assert!(
        FullRootArtifactError::InvalidPath("path is empty")
            .to_string()
            .contains("invalid artifact output path")
    );
    assert_eq!(
        FullRootArtifactError::InvalidStageId.to_string(),
        "invalid artifact stage id"
    );
    assert_eq!(
        FullRootArtifactError::ZeroDimensions.to_string(),
        "root frame dimensions must be non-zero"
    );
    assert_eq!(
        FullRootArtifactError::DimensionOverflow.to_string(),
        "root frame dimensions overflow RGBA size"
    );
    assert_eq!(
        FullRootArtifactError::EmptyPixels.to_string(),
        "root frame pixels are empty"
    );
}

fn assert_stable_encoding_error_messages() {
    assert_eq!(
        FullRootArtifactError::FrameHashMismatch.to_string(),
        "root frame pixel hash does not match its record"
    );
    assert_eq!(
        FullRootArtifactError::EmptyPng.to_string(),
        "encoded root PNG is empty"
    );
    assert_eq!(
        FullRootArtifactError::RgbaLength {
            expected: 8,
            actual: 4,
        }
        .to_string(),
        "root frame has 4 RGBA bytes; expected 8"
    );
}

fn assert_stable_filesystem_error_messages() {
    let io = || std::io::Error::other("opaque io failure");
    assert!(
        FullRootArtifactError::CreateDirectory(io())
            .to_string()
            .contains("artifact directory creation failed")
    );
    assert!(
        FullRootArtifactError::Encode(image::ImageError::IoError(io()))
            .to_string()
            .contains("root PNG encoding failed")
    );
    let json_error =
        serde_json::from_str::<serde_json::Value>("{").expect_err("invalid JSON must fail");
    assert!(
        FullRootArtifactError::ManifestEncode(json_error)
            .to_string()
            .contains("root manifest encoding failed")
    );
    assert!(
        FullRootArtifactError::Write {
            path: "frame.png".into(),
            source: io(),
        }
        .to_string()
        .contains("artifact write failed for frame.png")
    );
}

#[test]
fn full_root_manifest_roundtrips_with_frame_metadata() {
    let manifest = FullRootArtifactManifest::from_test_parts(
        2,
        3,
        "record",
        "pixels",
        "png",
        std::path::Path::new("frame.png"),
    );
    let frame = FrameRootMetadata {
        stage_id: "frame-000",
        png_path: std::path::PathBuf::from("frame.png"),
        manifest_path: std::path::PathBuf::from("frame.json"),
        width: 2,
        height: 3,
        root_record_hash: "record",
        pixel_hash: "pixels".to_owned(),
    };
    let bytes = serde_json::to_vec(&manifest).expect("manifest should serialize");
    let value = serde_json::from_slice::<serde_json::Value>(&bytes).expect("manifest should parse");
    assert_eq!(value["width"], 2);
    assert_eq!(value["height"], 3);
    assert_eq!(value["root_record_hash"], "record");
    assert_eq!(value["pixel_hash"], "pixels");
    assert_eq!(value["png_sha256"], "png");
    let _ = frame.manifest("png");
}

#[test]
fn hash_helper_matches_sha_output() {
    let hashed = sha256_hex(b"artifact");
    let expected = hex::encode(sha2::Sha256::digest(b"artifact"));
    assert_eq!(hashed, expected);
}
