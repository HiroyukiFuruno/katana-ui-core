#[test]
fn automatic_gutter_keeps_40_line_content_separate_from_painted_labels() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Resting);
    let output = render(&egui::Context::default(), &mut root, None);
    let frame = &output.evidence_text.record.frame;
    assert!(
        frame
            .viewport_bounds
            .x
            .saturating_sub(frame.surface_bounds.x)
            >= 52,
        "automatic gutter must provide the generic minimum hit column"
    );
    let (gutter, text) = output
        .evidence_text
        .artifact
        .paint_plan
        .operations
        .iter()
        .filter_map(|operation| match &operation.kind {
            TextSurfacePaintOperationKind::Texture { texture, bounds }
                if operation.layer == EguiTextSurfaceDrawLayer::Gutter
                    && texture.identity.starts_with("gutter:") =>
            {
                Some((Some(*bounds), None))
            }
            TextSurfacePaintOperationKind::Texture { bounds, .. }
                if operation.layer == EguiTextSurfaceDrawLayer::TextTexture =>
            {
                Some((None, Some(*bounds)))
            }
            _ => None,
        })
        .fold(
            (Vec::new(), Vec::new()),
            |(mut gutters, mut texts), value| {
                if let Some(bounds) = value.0 {
                    gutters.push(bounds);
                }
                if let Some(bounds) = value.1 {
                    texts.push(bounds);
                }
                (gutters, texts)
            },
        );
    assert!(!gutter.is_empty());
    assert!(!text.is_empty());
    assert!(gutter.iter().all(|gutter| {
        text.iter()
            .all(|text| gutter.x.saturating_add_unsigned(gutter.width) <= text.x)
    }));
}

#[test]
fn full_fixture_redraw_is_byte_stable_for_layout_and_composite_evidence() {
    let mut root = retained(FullTextCommandSurfaceScenarioId::Resting);
    let context = egui::Context::default();
    let first = render_input(&context, &mut root, public_motion_input());
    let second = render_input(&context, &mut root, public_motion_input());

    assert_eq!(
        first.evidence_text.record.frame, second.evidence_text.record.frame,
        "an unchanged root frame must preserve layout, rows, gutter, caret, selection, preedit, and accessibility evidence"
    );
    assert_eq!(
        first.evidence_text.artifact, second.evidence_text.artifact,
        "an unchanged root frame must preserve its text paint plan"
    );
    assert_eq!(
        first.evidence_composite, second.evidence_composite,
        "the KUC-owned final composite must be byte-stable across an unchanged redraw"
    );
}

#[test]
fn full_surface_fixture_covers_long_content_and_vs16_variants() {
    assert!(
        FIXTURE_TEXT.lines().count() > 40,
        "the KUC long-content fixture must exercise more than forty logical lines"
    );
    assert!(FIXTURE_TEXT.contains("⭐️"));
    assert!(FIXTURE_TEXT.contains('☆'));
}

#[path = "lifecycle/continuation_selection_uses.rs"]
mod continuation_selection_uses;
