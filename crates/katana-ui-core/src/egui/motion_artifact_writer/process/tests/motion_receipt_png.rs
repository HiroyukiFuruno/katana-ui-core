use super::*;

#[test]
fn json_serialization_errors_map_to_the_typed_motion_error() {
    let result = serde_json::from_slice::<serde_json::Value>(b"").map_err(json_error);
    assert!(matches!(result, Err(MotionArtifactError::Json(_))));
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(super) fn receipt(stage: &str, width: u32, height: u32, rgba: &[u8]) -> FullRootArtifact {
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(rgba, width, height, ColorType::Rgba8.into())
        .expect("test png encode");
    let dir = tempfile_dir("motion-process");
    let png_path = dir.join(format!("{stage}.png"));
    let manifest_path = dir.join(format!("{stage}.manifest.json"));
    std::fs::write(&png_path, &png).expect("test png write");
    let record_hash = format!("record-{stage}");
    let pixel_hash = sha256(rgba);
    let manifest = serde_json::json!({
        "width": width,
        "height": height,
        "root_record_hash": record_hash,
        "pixel_hash": pixel_hash,
        "png_sha256": sha256(&png),
    });
    std::fs::write(
        &manifest_path,
        serde_json::to_vec(&manifest).expect("manifest encode"),
    )
    .expect("manifest write");
    FullRootArtifact::from_test_parts(
        stage.to_owned(),
        png_path,
        manifest_path,
        width,
        height,
        record_hash,
        pixel_hash,
        sha256(&png),
    )
}

pub(super) fn receipt_from_png(
    stage: &str,
    width: u32,
    height: u32,
    png: &[u8],
) -> FullRootArtifact {
    let dir = tempfile_dir(stage);
    let png_path = dir.join(format!("{stage}.png"));
    let manifest_path = dir.join(format!("{stage}.manifest.json"));
    std::fs::write(&png_path, png).expect("test png write");
    let record_hash = format!("record-{stage}");
    let pixel_hash = "opaque-pixel-hash".to_owned();
    let png_sha = sha256(png);
    let manifest = serde_json::json!({
        "width": width,
        "height": height,
        "root_record_hash": record_hash,
        "pixel_hash": pixel_hash,
        "png_sha256": png_sha,
    });
    std::fs::write(
        &manifest_path,
        serde_json::to_vec(&manifest).expect("manifest encode"),
    )
    .expect("manifest write");
    FullRootArtifact::from_test_parts(
        stage.to_owned(),
        png_path,
        manifest_path,
        width,
        height,
        record_hash,
        pixel_hash,
        png_sha,
    )
}

#[test]
fn write_success_generates_motion_artifact() {
    let first = receipt("frame-000", 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    let second = receipt("frame-001", 2, 1, &[0, 255, 0, 255, 255, 0, 0, 255]);
    with_fake_ffmpeg("#dimensions 0:2x1", |output| {
        let artifact = MotionArtifactWriter::new()
            .write(
                &[first.clone(), second.clone()],
                output,
                MotionArtifactSettings::new(2, 2, 1),
            )
            .expect("motion write should pass");
        assert_eq!(artifact.manifest().frame_count, 2);
        assert_eq!(artifact.manifest().decoded_frame_count, 2);
        assert_eq!(artifact.manifest().decoded_width, 2);
        assert_eq!(artifact.manifest().decoded_height, 1);
        assert!(artifact.manifest_path().is_file());
    });
}

#[test]
fn write_rejects_invalid_and_non_rgba_png_payloads() {
    let invalid = receipt_from_png("frame-000", 1, 1, b"not-a-png");
    let output = tempfile_dir("motion-invalid-png-output");
    assert!(matches!(
        MotionArtifactWriter::new().write_full_root(
            std::slice::from_ref(&invalid),
            &output,
            MotionArtifactSettings::new(1, 1, 1),
        ),
        Err(MotionArtifactError::InvalidPng { .. })
    ));

    let mut rgb_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut rgb_png)
        .write_image(&[255, 0, 0], 1, 1, ColorType::Rgb8.into())
        .expect("RGB test png encode");
    let rgb = receipt_from_png("frame-000", 1, 1, &rgb_png);
    assert!(matches!(
        MotionArtifactWriter::new().write_full_root(
            std::slice::from_ref(&rgb),
            &output,
            MotionArtifactSettings::new(1, 1, 1),
        ),
        Err(MotionArtifactError::InvalidPng { .. })
    ));

    let mut corrupt_rgba_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut corrupt_rgba_png)
        .write_image(&[255, 0, 0, 255], 1, 1, ColorType::Rgba8.into())
        .expect("RGBA test png encode");
    let idat = corrupt_rgba_png
        .windows(4)
        .position(|window| window == b"IDAT")
        .expect("encoded PNG contains IDAT");
    corrupt_rgba_png[idat + 4] ^= 0xff;
    let corrupt = receipt_from_png("frame-000", 1, 1, &corrupt_rgba_png);
    assert!(matches!(
        MotionArtifactWriter::new().write_full_root(
            std::slice::from_ref(&corrupt),
            &output,
            MotionArtifactSettings::new(1, 1, 1),
        ),
        Err(MotionArtifactError::InvalidPng { .. })
    ));
}

pub(super) fn tempfile_dir(label: &str) -> PathBuf {
    let sequence = TEMP_DIR_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "kuc-motion-process-{}-{}-{}",
        label,
        std::process::id(),
        sequence
    ));
    std::fs::create_dir_all(&path).expect("temp directory should create");
    path
}
