use super::*;

pub(super) fn input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT),
        )),
        ..Default::default()
    }
}

#[test]
fn run_frame_rejects_serial_overflow_before_rendering() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");
    session.frame_serial = u64::MAX;

    assert!(matches!(
        session.run_frame(input()),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "native frame serial overflow"
    ));
}

#[test]
fn run_frame_without_ime_commit_returns_the_rendered_frame_without_observations() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");

    let frame = session
        .run_frame(input())
        .expect("a frame without IME input should render");
    assert!(frame.observations.is_none());
    assert_eq!(frame.width, SURFACE_WIDTH as u32);
    assert_eq!(frame.height, SURFACE_HEIGHT as u32);
}

#[test]
fn run_frame_propagates_a_zero_sized_input_as_a_root_error() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");

    assert!(matches!(
        session.run_frame(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::ZERO)),
            ..Default::default()
        }),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message.contains("artifact canvas must have non-zero dimensions")
    ));
}

#[test]
fn observation_rejects_a_tree_without_an_accesskit_text_input_node() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");
    let mut rendered = None;
    let mut output = session.context.run_ui(input(), |ui| {
        rendered = Some(session.root.show(ui, &surface::trace_style()));
    });
    output.textures_delta.clear();
    let root_output = rendered
        .expect("root closure must run")
        .expect("root frame must render");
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

    assert!(matches!(
        observations::extract(&session.root, &root_output, &update, "日本語", 1),
        Err(KucUnicodeColorGlyphEvidenceError::MissingAccessKitNode)
    ));
}

#[test]
fn observation_rejects_an_accesskit_text_input_without_bounds() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");
    let mut rendered = None;
    let mut output = session.context.run_ui(input(), |ui| {
        rendered = Some(session.root.show(ui, &surface::trace_style()));
    });
    output.textures_delta.clear();
    let root_output = rendered
        .expect("root closure must run")
        .expect("root frame must render");
    let node = egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput);
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![(1.into(), node)],
        tree: None,
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 1.into(),
    };

    assert!(matches!(
        observations::extract(&session.root, &root_output, &update, "日本語", 1),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "native AccessKit bounds missing"
    ));
}

#[test]
fn observation_rejects_an_accesskit_text_input_without_value() {
    let mut session =
        KucNativeUnicodeEvidenceSession::new(KucUnicodeColorGlyphEvidenceOptions::default())
            .expect("platform emoji font must be installed for the root contract");
    let mut rendered = None;
    let mut output = session.context.run_ui(input(), |ui| {
        rendered = Some(session.root.show(ui, &surface::trace_style()));
    });
    output.textures_delta.clear();
    let root_output = rendered
        .expect("root closure must run")
        .expect("root frame must render");
    let mut node = egui::accesskit::Node::new(egui::accesskit::Role::MultilineTextInput);
    node.set_bounds(egui::accesskit::Rect {
        x0: 0.0,
        y0: 0.0,
        x1: 100.0,
        y1: 24.0,
    });
    let update = egui::accesskit::TreeUpdate {
        nodes: vec![(1.into(), node)],
        tree: None,
        tree_id: egui::accesskit::TreeId::ROOT,
        focus: 1.into(),
    };

    assert!(matches!(
        observations::extract(&session.root, &root_output, &update, "日本語", 1),
        Err(KucUnicodeColorGlyphEvidenceError::RootTrace(message))
            if message == "native AccessKit text missing"
    ));
}
