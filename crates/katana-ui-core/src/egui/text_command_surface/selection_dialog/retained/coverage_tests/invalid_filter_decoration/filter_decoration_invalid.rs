use super::*;

pub(super) fn lease(
    revision: u64,
    include_validity: Option<SearchFilterValidity>,
    exclude_validity: Option<SearchFilterValidity>,
) -> SelectionDialogProjectionLease {
    let target = KucDialogTarget::from_opaque_bytes(b"mode");
    let mode = SearchResultMode {
        target: target.clone(),
        label: "All".into(),
        query: String::new(),
        include: Some("path".into()),
        exclude: Some("generated".into()),
        options: Vec::new(),
        history: Vec::new(),
        results: Vec::new(),
        searched: false,
    };
    let mut presentation = SearchModePresentation::new();
    if let Some(validity) = include_validity {
        presentation = presentation.include_validity(validity);
    }
    if let Some(validity) = exclude_validity {
        presentation = presentation.exclude_validity(validity);
    }
    SelectionDialogProjectionLease::new(
        revision,
        "Search",
        controls(),
        SelectionDialogProjection::Search(SearchResultProjection {
            modes: vec![mode],
            active_mode: target.clone(),
        }),
    )
    .expect("valid search lease")
    .search_mode_presentation(target, presentation)
    .expect("valid search mode presentation")
}

pub(super) fn show(
    state: &mut SelectionDialogRetainedState,
    context: &egui::Context,
    style: &TextCommandSurfaceStyle,
) -> SelectionDialogOutput {
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(TEST_SCREEN_WIDTH, TEST_SCREEN_HEIGHT),
            )),
            ..Default::default()
        },
        |ui| result = Some(state.show(ui.ctx(), style)),
    );
    output.textures_delta.clear();
    result
        .expect("dialog frame")
        .expect("dialog paint")
        .expect("dialog remains open")
}

pub(super) fn annotation_fills(output: &SelectionDialogOutput) -> Vec<(UiRect, Rgba, UiRect)> {
    output
        .paint_plan
        .operations
        .iter()
        .filter_map(|operation| match (&operation.layer, &operation.kind) {
            (
                EguiTextSurfaceDrawLayer::Annotation,
                TextSurfacePaintOperationKind::Fill { bounds, color_rgba },
            ) => Some((*bounds, *color_rgba, operation.clip_bounds)),
            _ => None,
        })
        .collect()
}

#[test]
fn search_filter_invalid_decoration_is_scoped_and_tracks_sync_in_paint_plan() {
    let style = invalid_filter_style();
    let resources = PlatformTextRasterResources::new(PlatformTextRasterConfig::default());
    let mut state = SelectionDialogRetainedState::new(
        lease(
            1,
            Some(SearchFilterValidity::Invalid),
            Some(SearchFilterValidity::Valid),
        ),
        &resources,
    );
    let context = egui::Context::default();

    let include_invalid = show(&mut state, &context, &style);
    let include_lines = annotation_fills(&include_invalid);
    assert_eq!(include_lines.len(), 1, "only invalid include is decorated");
    assert_underlines_field_bottom(&include_invalid, &include_lines[0]);
    let include_bounds = include_lines[0].0;

    state
        .synchronize(lease(
            2,
            Some(SearchFilterValidity::Valid),
            Some(SearchFilterValidity::Invalid),
        ))
        .expect("switch validity and synchronize");
    let exclude_invalid = show(&mut state, &context, &style);
    let exclude_lines = annotation_fills(&exclude_invalid);
    assert_eq!(exclude_lines.len(), 1, "only invalid exclude is decorated");
    assert_underlines_field_bottom(&exclude_invalid, &exclude_lines[0]);
    assert_ne!(exclude_lines[0].0, include_bounds);
    assert!(exclude_lines[0].0.y > include_bounds.y);

    assert_no_filter_decoration(
        &mut state,
        &context,
        &style,
        3,
        None,
        "unspecified validity has no invalid decoration",
    );
    assert_no_filter_decoration(
        &mut state,
        &context,
        &style,
        4,
        Some(SearchFilterValidity::Valid),
        "valid filters have no invalid decoration",
    );
}

pub(super) fn invalid_filter_style() -> TextCommandSurfaceStyle {
    let mut theme = ThemeSnapshot::dark();
    theme.colors.retain(|token| token.name != "invalid");
    theme.colors.push(ColorToken {
        name: "invalid".into(),
        rgba: INVALID_COLOR,
    });
    TextCommandSurfaceStyle::from_theme(&theme).expect("custom theme style")
}

pub(super) fn assert_no_filter_decoration(
    state: &mut SelectionDialogRetainedState,
    context: &egui::Context,
    style: &TextCommandSurfaceStyle,
    revision: u64,
    validity: Option<SearchFilterValidity>,
    message: &str,
) {
    state
        .synchronize(lease(revision, validity, validity))
        .expect("synchronize filter validity");
    let output = show(state, context, style);
    assert!(annotation_fills(&output).is_empty(), "{message}");
}
