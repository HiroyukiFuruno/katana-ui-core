use super::*;

use crate::text_raster::{
    PlatformEmojiFontCandidate, PlatformFontCatalog, PlatformFontCatalogPolicy,
    PlatformFontProfile, PlatformFontSha256, PlatformTextRasterConfig,
};

use std::fs;

use std::path::PathBuf;

#[test]
fn required_range_finds_existing_target() {
    assert_eq!(
        required_range("a⭐️b", "⭐️").expect("grapheme range exists"),
        (1, 7)
    );
}

#[test]
fn required_range_reports_missing_target() {
    assert!(matches!(
        required_range("hello", "missing"),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(_))
    ));
}

#[test]
fn capture_composite_validation_rejects_empty_pixels_and_accepts_real_rgba() {
    assert!(matches!(
        ensure_non_empty_composite(&[]),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "retained root produced an empty RGBA composite"
    ));
    assert!(ensure_non_empty_composite(&[1, 2, 3, 4]).is_ok());
}

#[test]
fn capture_extract_accesskit_text_input_rejects_missing_text_input_node() {
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![],
        tree: Some(egui::accesskit::TreeInfo {
            root: 0.into(),
            toolkit_name: None,
            toolkit_version: None,
        }),
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 0.into(),
    };
    let error = extract_accesskit_text_input(&update).expect_err("multiline input is mandatory");
    assert!(matches!(
        error,
        KucUnicodeColorGlyphEvidenceError::MissingAccessKitNode
    ));
}

#[test]
fn capture_extract_accesskit_text_input_rejects_input_without_value() {
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![(
            egui::accesskit::NodeId(1),
            egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput),
        )],
        tree: Some(egui::accesskit::TreeInfo {
            root: 0.into(),
            toolkit_name: None,
            toolkit_version: None,
        }),
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 0.into(),
    };
    let error = extract_accesskit_text_input(&update).expect_err("value is required");
    assert!(matches!(
        error,
        KucUnicodeColorGlyphEvidenceError::InvalidAccessKitNode { reason } if reason == "multiline text input value is missing"
    ));
}

#[test]
fn capture_extract_accesskit_text_input_rejects_input_without_bounds() {
    let mut node = egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput);
    node.set_value("fixture");

    let update = egui::accesskit::TreeUpdate {
        nodes: vec![(egui::accesskit::NodeId(1), node)],
        tree: Some(egui::accesskit::TreeInfo {
            root: 0.into(),
            toolkit_name: None,
            toolkit_version: None,
        }),
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 0.into(),
    };
    let error = extract_accesskit_text_input(&update).expect_err("bounds are required");
    assert!(matches!(
        error,
        KucUnicodeColorGlyphEvidenceError::InvalidAccessKitNode { reason } if reason == "multiline text input bounds are missing"
    ));
}

#[path = "capture_tests/capture_face_font.rs"]
mod capture_face_font;
