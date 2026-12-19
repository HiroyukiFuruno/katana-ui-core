use super::*;

#[cfg(feature = "native-ime-evidence")]
#[test]
fn live_unicode_observer_runtime_binds_native_shapes_to_one_forwarded_frame() {
    let mut presentation = host_context_presentation();
    let value = "日本語 ⭐️ / ☆ / 👩‍💻";
    presentation.text.value = value.to_owned();
    presentation.text.selection_start = 0;
    presentation.text.selection_end = value.len();
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        1,
        b"live-unicode-runtime".to_vec(),
        presentation,
        TextCommandSurfaceStyle::standard().expect("standard style"),
    )
    .expect("runtime token");
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(token)
        .expect("runtime root");
    let context = egui::Context::default();
    context.enable_accesskit();
    let frame = host_frame(&context, &mut root, Vec::new());
    let value = "日本語 ⭐️ / ☆ / 👩‍💻";
    let star = value.find("⭐️").expect("star");
    let control = value.find('☆').expect("control");
    let primary = frame
        .observe_unicode((star, star + "⭐️".len()))
        .expect("primary");
    let contrast = frame
        .observe_unicode((control, control + "☆".len()))
        .expect("contrast");
    assert_ne!(primary.crop().pixels, contrast.crop().pixels);
    let receipt = frame
        .forward_events_once(&mut live_unicode_support::LiveForwarder::default())
        .expect("receipt");
    let (native, crop, hashes) = primary
        .native_observations(&contrast, &receipt, (0, "日本語".len()))
        .expect("native interop");
    assert_eq!(2, native.hit_tests.len());
    assert_eq!(crop.control_width, contrast.crop().bounds.width);
    assert_eq!(
        receipt.frame_serial().to_string(),
        primary.frame_id().rsplit(':').next().unwrap()
    );
    assert!(hashes.receipt_sha256.len() == 64);
    {
        use katana_ui_core::native_ime_evidence::{
            NativeImeEvidenceArtifact, NativeImeTranscript, NativeImeVerificationError,
            NativeImeVerificationExpectations, NativeRunBinding, SCHEMA_VERSION,
        };
        let artifact = NativeImeEvidenceArtifact {
            schema_version: SCHEMA_VERSION.into(),
            revision: "runtime-contract".into(),
            platform: std::env::consts::OS.into(),
            run: NativeRunBinding {
                run_id: "synthetic-live-root".into(),
                challenge: "runtime-challenge".into(),
                producer_id: "contract-test".into(),
                runner_id: "contract-runner".into(),
                input_method: "RawInput".into(),
                origin: "synthetic".into(),
            },
            ime: NativeImeTranscript {
                preedit: "にほんご".into(),
                commit: native.committed_text.clone(),
                preedit_sequence: 1,
                commit_sequence: 2,
            },
            scalar_sequence: primary.scalars().to_vec(),
            rgba_crop: crop,
            observations: hashes,
            frame_observations: native,
            artifact_sha256: String::new(),
        }
        .seal()
        .expect("existing artifact writer");
        assert!(artifact.has_valid_digest().expect("digest"));
        let expected = NativeImeVerificationExpectations {
            revision: artifact.revision.clone(),
            platform: artifact.platform.clone(),
            run_id: artifact.run.run_id.clone(),
            challenge: artifact.run.challenge.clone(),
            producer_id: artifact.run.producer_id.clone(),
            runner_id: artifact.run.runner_id.clone(),
            attested_artifact_sha256: artifact.artifact_sha256.clone(),
        };
        assert_eq!(
            artifact.verify(&expected),
            Err(NativeImeVerificationError::InvalidOrigin)
        );
    }
    assert!(
        primary
            .native_observations(&contrast, &receipt, (1, 9))
            .is_err()
    );
    assert!(
        primary
            .validate_binding(
                primary.root_id(),
                "different-frame",
                primary.root_record_hash(),
                primary.root_rgba_hash()
            )
            .is_err()
    );
    assert!(
        primary
            .validate_binding(
                primary.root_id(),
                primary.frame_id(),
                primary.root_record_hash(),
                "tampered-rgba"
            )
            .is_err()
    );

    let mut updated_presentation = host_context_presentation();
    let updated_value = "更新 日本語 ⭐️ / ☆ / 👩‍💻";
    updated_presentation.text.value = updated_value.to_owned();
    updated_presentation.text.selection_start = 0;
    updated_presentation.text.selection_end = updated_value.len();
    let updated_token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        2,
        b"live-unicode-runtime".to_vec(),
        updated_presentation,
        TextCommandSurfaceStyle::standard().expect("updated style"),
    )
    .expect("updated token");
    root.synchronize_with_lease(EguiTextCommandSurfaceHostProjectionLease::new(
        updated_token,
        |_context: KucRootEventBatchContext| Ok(None),
    ))
    .expect("updated lease");
    let updated_frame = host_frame(&context, &mut root, Vec::new());
    let updated_star = updated_value.find("⭐️").expect("updated star");
    let updated_control = updated_value.find('☆').expect("updated control");
    let updated_primary = updated_frame
        .observe_unicode((updated_star, updated_star + "⭐️".len()))
        .expect("updated primary");
    let updated_contrast = updated_frame
        .observe_unicode((updated_control, updated_control + "☆".len()))
        .expect("updated contrast");
    let updated_receipt = updated_frame
        .forward_events_once(&mut live_unicode_support::LiveForwarder::default())
        .expect("updated receipt");
    assert!(
        updated_primary
            .native_observations(&updated_contrast, &receipt, (0, 6))
            .is_err(),
        "a receipt from the prior frame must not bind to the current observations"
    );
    assert!(
        primary
            .native_observations(&updated_contrast, &receipt, (0, 6))
            .is_err(),
        "old primary must not bind to updated control"
    );
    assert!(
        updated_primary
            .native_observations(&contrast, &updated_receipt, (0, 6))
            .is_err(),
        "updated primary must not bind to old control"
    );
    updated_primary
        .native_observations(&updated_contrast, &updated_receipt, (0, 6))
        .expect("updated observations");
}
