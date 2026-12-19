use super::*;

#[test]
fn serialization_error_conversion_preserves_a_real_json_serializer_failure() {
    let invalid_json_map = BTreeMap::from([(vec![1_u8, 2], "value")]);
    let source =
        serde_json::to_vec(&invalid_json_map).expect_err("JSON object keys cannot be byte arrays");
    let expected_source = source.source().map(ToString::to_string);
    let error = serialization_error(source);
    assert!(matches!(
        error,
        KucUnicodeColorGlyphEvidenceError::Serialization(message)
            if !message.is_empty() && expected_source.is_none_or(|source| message.contains(&source))
    ));
}

pub(super) fn stable_hash_artifact() -> KucUnicodeColorGlyphEvidence {
    KucUnicodeColorGlyphEvidence {
        schema: "kana-unicode-evidence".to_string(),
        schema_version: 1,
        profile: KucUnicodeColorGlyphEvidenceProfileArtifact {
            profile_id: "x".to_string(),
            catalog_fingerprint: "f1".to_string(),
        },
        catalog_face: KucColorEmojiFaceArtifact {
            profile_id: "x".to_string(),
            family: "Noto Color Emoji".to_string(),
            source_file_path: "/tmp/example.ttf".to_string(),
            raw_file_sha256: PlatformFontSha256::digest(b"fixture").to_hex(),
            catalog_fingerprint: "f1".to_string(),
        },
        graphemes: Vec::new(),
        ime: surrogate_ime_artifact(),
        caret: KucCaretArtifact {
            bounds: KucBounds::new(0, 0, 1, 1),
        },
        hit_tests: Vec::new(),
        star: KucRgbaCropArtifact {
            bounds: KucBounds::new(0, 0, 1, 1),
            rgba_sha256: "s1".to_string(),
            pixel_count: 1,
            chromatic_pixel_count: 1,
        },
        control_star: KucRgbaCropArtifact {
            bounds: KucBounds::new(0, 1, 1, 1),
            rgba_sha256: "s2".to_string(),
            pixel_count: 1,
            chromatic_pixel_count: 0,
        },
        accesskit_text_input: KucAccessKitNodeArtifact {
            node_id: "node".to_string(),
            role: "MultilineTextInput".to_string(),
            value: "value".to_string(),
            scalar_sequence: vec![1],
            bounds: KucBounds::new(0, 0, CANONICAL_NODE_SIZE, CANONICAL_NODE_SIZE),
        },
        chromatic_pixel_delta: 1,
        accesskit_text_snapshot_hash: "snap".to_string(),
        root_frame_hash: "frame".to_string(),
        root_record_hash: "record".to_string(),
        root_rgba_hash: "rgba".to_string(),
        artifact_sha256: String::new(),
    }
}

pub(super) fn json_route_artifact() -> KucUnicodeColorGlyphEvidence {
    KucUnicodeColorGlyphEvidence {
        schema: "schema".to_string(),
        schema_version: 1,
        profile: KucUnicodeColorGlyphEvidenceProfileArtifact {
            profile_id: "profile".to_string(),
            catalog_fingerprint: "catalog".to_string(),
        },
        catalog_face: json_route_catalog_face(),
        graphemes: Vec::new(),
        ime: KucImeArtifact {
            preedit_scalar_sequence: Vec::new(),
            commit_scalar_sequence: Vec::new(),
            preedit_event_seen: true,
            commit_event_seen: true,
        },
        caret: KucCaretArtifact {
            bounds: KucBounds::new(0, 0, 1, 1),
        },
        hit_tests: Vec::new(),
        star: KucRgbaCropArtifact {
            bounds: KucBounds::new(0, 0, 1, 1),
            rgba_sha256: "star".to_string(),
            pixel_count: 1,
            chromatic_pixel_count: 1,
        },
        control_star: KucRgbaCropArtifact {
            bounds: KucBounds::new(0, 0, 1, 1),
            rgba_sha256: "control".to_string(),
            pixel_count: 1,
            chromatic_pixel_count: 0,
        },
        accesskit_text_input: KucAccessKitNodeArtifact {
            node_id: "node".to_string(),
            role: "MultilineTextInput".to_string(),
            value: "value".to_string(),
            scalar_sequence: vec![1],
            bounds: KucBounds::new(0, 0, 1, 1),
        },
        chromatic_pixel_delta: 1,
        accesskit_text_snapshot_hash: "snapshot".to_string(),
        root_frame_hash: "frame".to_string(),
        root_record_hash: "record".to_string(),
        root_rgba_hash: "rgba".to_string(),
        artifact_sha256: String::new(),
    }
}

pub(super) fn surrogate_ime_artifact() -> KucImeArtifact {
    KucImeArtifact {
        preedit_scalar_sequence: PREEDIT_SURROGATE_SEQUENCE.to_vec(),
        commit_scalar_sequence: COMMIT_SURROGATE_SEQUENCE.to_vec(),
        preedit_event_seen: true,
        commit_event_seen: true,
    }
}

pub(super) fn json_route_catalog_face() -> KucColorEmojiFaceArtifact {
    KucColorEmojiFaceArtifact {
        profile_id: "profile".to_string(),
        family: "family".to_string(),
        source_file_path: "font.ttf".to_string(),
        raw_file_sha256: "raw".to_string(),
        catalog_fingerprint: "catalog".to_string(),
    }
}
