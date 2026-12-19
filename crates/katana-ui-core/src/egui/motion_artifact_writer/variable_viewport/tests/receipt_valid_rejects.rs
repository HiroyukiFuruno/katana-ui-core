use super::*;

pub(super) fn receipt_from_png(
    root: &Path,
    stage: &str,
    width: u32,
    height: u32,
    png: &[u8],
) -> OpaqueRootArtifactReceipt {
    let png_path = root.join(format!("{stage}.png"));
    let manifest_path = root.join(format!("{stage}.manifest.json"));
    std::fs::write(&png_path, png).expect("test PNG should write");
    let root_record_hash = format!("record-{stage}");
    let pixel_hash = "opaque-pixel-hash".to_owned();
    let png_sha256 = hash_sha256(png);
    std::fs::write(
        &manifest_path,
        serde_json::to_vec(&serde_json::json!({
            "width": width,
            "height": height,
            "root_record_hash": root_record_hash,
            "pixel_hash": pixel_hash,
            "png_sha256": png_sha256,
        }))
        .expect("test provenance should encode"),
    )
    .expect("test provenance should write");
    let artifact = FullRootArtifact::from_test_parts(
        stage.to_owned(),
        png_path,
        manifest_path,
        width,
        height,
        root_record_hash.clone(),
        pixel_hash,
        png_sha256,
    );
    OpaqueRootArtifactReceipt::from_test_parts(
        artifact,
        Some(valid_motion_semantics(&root_record_hash, true, true)),
    )
}

pub(super) fn valid_motion_semantics(
    root_record_hash: &str,
    ime_preedit_event_seen: bool,
    ime_commit_event_seen: bool,
) -> MotionFrameSemanticEvidence {
    MotionFrameSemanticEvidence {
        root_record_hash: root_record_hash.to_owned(),
        star_scalar_sequence: STAR_TEXT.chars().map(u32::from).collect(),
        star_chromatic_pixel_count: 1,
        control_star_chromatic_pixel_count: 0,
        star_hit_test_seen: true,
        ime_preedit_event_seen,
        ime_commit_event_seen,
        expected_accesskit_text_input_value: "⭐️入力".to_owned(),
        accesskit_text_input_nodes: vec![valid_accesskit_text_input_node()],
        accesskit_snapshot_hash: format!("accesskit-{root_record_hash}"),
    }
}

pub(super) fn valid_accesskit_text_input_node() -> AccessKitTextInputNode {
    let value = "⭐️入力".to_owned();
    AccessKitTextInputNode {
        role: AccessKitTextInputRole::MultilineTextInput,
        scalar_sequence: value.chars().map(u32::from).collect(),
        value: Some(value),
        bounds: Some(AccessKitTextInputBounds {
            x0_bits: 0.0_f64.to_bits(),
            y0_bits: 0.0_f64.to_bits(),
            x1_bits: 320.0_f64.to_bits(),
            y1_bits: 240.0_f64.to_bits(),
        }),
    }
}

#[test]
fn normalization_uses_max_canvas_and_top_left_black_padding() {
    let small = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
    let large = RgbaImage::from_pixel(2, 2, Rgba([0, 255, 0, 255]));
    let normalized = normalize_frames(&[small, large], 2, 2);
    assert_eq!(normalized[0].get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(normalized[0].get_pixel(1, 1).0, [0, 0, 0, 255]);
    assert_eq!(normalized[1].get_pixel(1, 1).0, [0, 255, 0, 255]);
}

#[test]
fn variable_receipt_validation_rejects_invalid_image_payloads() {
    let root = temp_dir("receipt-content");
    let bad_sha = receipt(&root, "frame-000", 1, 1, &[255, 0, 0, 255]);
    std::fs::write(bad_sha.artifact().png_path(), b"tampered").expect("test PNG should mutate");
    assert!(matches!(
        load_receipts(&[bad_sha]),
        Err(MotionArtifactError::BadPngSha { .. })
    ));

    let invalid_root = root.join("invalid");
    std::fs::create_dir_all(&invalid_root).expect("invalid root should create");
    let invalid = receipt_from_png(&invalid_root, "frame-000", 1, 1, b"not-a-png");
    assert!(matches!(
        load_receipts(&[invalid]),
        Err(MotionArtifactError::InvalidPng { .. })
    ));

    let mut rgb_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut rgb_png)
        .write_image(&[255, 0, 0], 1, 1, ColorType::Rgb8.into())
        .expect("RGB test PNG should encode");
    let rgb_root = root.join("rgb");
    std::fs::create_dir_all(&rgb_root).expect("RGB root should create");
    let rgb = receipt_from_png(&rgb_root, "frame-000", 1, 1, &rgb_png);
    assert!(matches!(
        load_receipts(&[rgb]),
        Err(MotionArtifactError::InvalidPng { .. })
    ));

    let mut corrupt_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut corrupt_png)
        .write_image(&[255, 0, 0, 255], 1, 1, ColorType::Rgba8.into())
        .expect("RGBA test PNG should encode");
    let idat = corrupt_png
        .windows(4)
        .position(|window| window == b"IDAT")
        .expect("encoded PNG should contain IDAT");
    corrupt_png[idat + 4] ^= u8::MAX;
    let corrupt_root = root.join("corrupt");
    std::fs::create_dir_all(&corrupt_root).expect("corrupt root should create");
    let corrupt = receipt_from_png(&corrupt_root, "frame-000", 1, 1, &corrupt_png);
    assert!(matches!(
        load_receipts(&[corrupt]),
        Err(MotionArtifactError::InvalidPng { .. })
    ));
}

#[test]
fn variable_receipt_validation_rejects_dimensions_and_empty_pixels() {
    let root = temp_dir("receipt-pixels");
    let mut one_pixel_png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut one_pixel_png)
        .write_image(&[255, 0, 0, 255], 1, 1, ColorType::Rgba8.into())
        .expect("RGBA test PNG should encode");
    let wrong = receipt_from_png(&root, "frame-000", 2, 1, &one_pixel_png);
    assert!(matches!(
        load_receipts(&[wrong]),
        Err(MotionArtifactError::WrongDimensions { .. })
    ));

    let empty_root = root.join("empty");
    std::fs::create_dir_all(&empty_root).expect("empty root should create");
    let empty = receipt(&empty_root, "frame-000", 1, 1, &[0, 0, 0, 0]);
    assert!(matches!(
        load_receipts(&[empty]),
        Err(MotionArtifactError::EmptyPixels(_))
    ));
}
