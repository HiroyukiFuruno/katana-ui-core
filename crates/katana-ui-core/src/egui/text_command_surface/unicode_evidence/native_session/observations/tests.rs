use super::*;

const SURFACE_SIZE: egui::Vec2 = egui::vec2(640.0, 240.0);
const ACCESSKIT_WIDTH: f64 = 100.0;
const ACCESSKIT_HEIGHT: f64 = 24.0;

fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SURFACE_SIZE)),
        ..Default::default()
    }
}

fn rendered_root_output() -> (
    super::super::KucNativeUnicodeEvidenceSession,
    crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) {
    let mut session = super::super::KucNativeUnicodeEvidenceSession::new(
        super::super::KucUnicodeColorGlyphEvidenceOptions::default(),
    )
    .expect("platform emoji font must be installed for the root contract");
    let mut rendered = None;
    let mut output = session.context.run_ui(input(), |ui| {
        rendered = Some(session.root.show(ui, &super::super::surface::trace_style()));
    });
    output.textures_delta.clear();
    (
        session,
        rendered
            .expect("root closure must run")
            .expect("root frame must render"),
    )
}

fn accesskit_update(value: &str) -> egui::accesskit::TreeUpdate {
    let mut node = egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput);
    node.set_bounds(egui::accesskit::Rect {
        x0: 0.0,
        y0: 0.0,
        x1: ACCESSKIT_WIDTH,
        y1: ACCESSKIT_HEIGHT,
    });
    node.set_value(value);
    egui::accesskit::TreeUpdate {
        nodes: vec![(1.into(), node)],
        tree: None,
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 1.into(),
    }
}

#[test]
fn checked_u32_rejects_values_outside_the_evidence_contract() {
    assert_eq!(
        checked_u32(17_usize, "unused").expect("small values fit"),
        17
    );
    assert!(matches!(
        checked_u32(u64::MAX, "width overflow"),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "width overflow"
    ));
}

#[test]
fn committed_range_rejects_underflow_mismatch_and_utf8_split() {
    let (session, mut root_output) = rendered_root_output();
    let update = accesskit_update(&root_output.evidence_text.raster.text);
    root_output.evidence_text.record.frame.caret = 0;
    assert!(matches!(
        extract(&session.root, &root_output, &update, "日本語", 1),
        Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "committed range underflow"
    ));

    root_output.evidence_text.record.frame.caret = 3;
    assert!(matches!(
        extract(&session.root, &root_output, &update, "x", 1),
        Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "committed range does not match commit"
    ));

    root_output.evidence_text.record.frame.caret = 1;
    assert!(matches!(
        extract(&session.root, &root_output, &update, "x", 1),
        Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "committed range does not match commit"
    ));
}

#[test]
fn extract_rejects_a_missing_control_scalar_after_rendering() {
    let (session, mut root_output) = rendered_root_output();
    root_output.evidence_text.raster.text = root_output.evidence_text.raster.text.replace('☆', "");
    let update = accesskit_update(&root_output.evidence_text.raster.text);

    assert!(matches!(
        extract(&session.root, &root_output, &update, "", 1),
        Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "native star/control scalar range missing"
    ));
}

#[test]
fn extract_rejects_a_committed_range_end_that_does_not_fit_u32() {
    let (session, mut root_output) = rendered_root_output();
    root_output.evidence_text.record.frame.caret = usize::MAX;
    let update = accesskit_update(&root_output.evidence_text.raster.text);

    assert!(matches!(
        extract(&session.root, &root_output, &update, "", 1),
        Err(super::super::KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "committed range end overflow"
    ));
}
