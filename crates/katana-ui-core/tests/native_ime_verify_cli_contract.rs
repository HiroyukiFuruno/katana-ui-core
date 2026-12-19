#![cfg(feature = "native-ime-evidence")]

use katana_ui_core::native_ime_evidence::{
    AccessKitObservation, Bounds, HitTestObservation, NativeFrameObservations,
    NativeImeEvidenceArtifact, NativeImeTranscript, NativeImeVerificationExpectations,
    NativeObservationHashes, NativeRunBinding, RgbaCropObservation, SCHEMA_VERSION,
};

use std::{fs, path::PathBuf, process::Command};

fn paths(label: &str) -> (PathBuf, PathBuf) {
    let root =
        std::env::temp_dir().join(format!("kuc-native-ime-cli-{label}-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    (root.join("artifact.json"), root.join("expectations.json"))
}

#[test]
fn cli_rejects_missing_arguments_and_shared_trusted_input() {
    let missing = Command::new(env!("CARGO_BIN_EXE_kuc-native-ime-verify"))
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("usage:"));

    let (artifact_path, _) = paths("same");
    fs::write(&artifact_path, b"{}").unwrap();
    let same = Command::new(env!("CARGO_BIN_EXE_kuc-native-ime-verify"))
        .args([artifact_path.as_os_str(), artifact_path.as_os_str()])
        .output()
        .unwrap();
    assert!(!same.status.success());
    assert!(String::from_utf8_lossy(&same.stderr).contains("independently"));
    let _ = fs::remove_dir_all(artifact_path.parent().unwrap());
}

#[test]
fn cli_reports_verification_and_json_decode_failures() {
    let (artifact_path, expectations_path) = paths("verification-failure");
    let mut artifact = valid_artifact();
    artifact.run.origin = "synthetic".to_owned();
    artifact = artifact.seal().unwrap();
    fs::write(&artifact_path, serde_json::to_vec(&artifact).unwrap()).unwrap();
    fs::write(
        &expectations_path,
        serde_json::to_vec(&expectations(&artifact)).unwrap(),
    )
    .unwrap();

    let verification = Command::new(env!("CARGO_BIN_EXE_kuc-native-ime-verify"))
        .args([artifact_path.as_os_str(), expectations_path.as_os_str()])
        .output()
        .unwrap();
    assert!(!verification.status.success());
    let stderr = String::from_utf8_lossy(&verification.stderr);
    assert!(stderr.contains("InvalidOrigin"), "{stderr}");
    let _ = fs::remove_dir_all(artifact_path.parent().unwrap());

    let (artifact_path, expectations_path) = paths("decode-failure");
    fs::write(&artifact_path, b"{").unwrap();
    fs::write(&expectations_path, b"{}").unwrap();
    let decode = Command::new(env!("CARGO_BIN_EXE_kuc-native-ime-verify"))
        .args([artifact_path.as_os_str(), expectations_path.as_os_str()])
        .output()
        .unwrap();
    assert!(!decode.status.success());
    let stderr = String::from_utf8_lossy(&decode.stderr);
    assert!(
        stderr.contains("EOF") || stderr.contains("expected"),
        "{stderr}"
    );
    let _ = fs::remove_dir_all(artifact_path.parent().unwrap());
}

#[path = "native_ime_verify_cli_contract/artifact_expectations.rs"]
mod artifact_expectations;
use artifact_expectations::{expectations, valid_artifact};
