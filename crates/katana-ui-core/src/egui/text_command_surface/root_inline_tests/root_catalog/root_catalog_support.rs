use super::*;

pub(super) fn metrics_root(
    value: &str,
) -> Result<EguiTextCommandSurfaceRoot, Box<dyn std::error::Error>> {
    let mut surface = selected_surface();
    let mut presentation =
        crate::text_surface::TextSurfacePresentation::from_props(surface.props());
    presentation.value = value.to_owned();
    presentation.selection_start = 0;
    presentation.selection_end = value.len();
    presentation.automatic_gutter = Some(TextSurfaceAutomaticGutterPresentation::new());
    assert!(surface.synchronize_presentation(presentation));
    let surface = EguiTextCommandSurface::new(surface)
        .with_toolbar(
            CommandChromeToolbar::new()
                .command_family(CommandChromeFamilyId::new("metrics-primary"))
                .action(CommandChromeAction::new("base", "本文 ⭐️")),
        )
        .with_floating_toolbar(
            CommandChromeToolbar::new()
                .command_family(CommandChromeFamilyId::new("metrics-floating"))
                .action(CommandChromeAction::new("float", "選択")),
            FloatingCommandToolbarVisibility::Visible,
        )
        .with_search_strip(search_strip())
        .with_context_menu(ContextMenuPresentation {
            visible: true,
            items: vec![ContextMenuPresentationItem::action(
                "context-format",
                "整形 ⭐️",
            )],
        });
    Ok(EguiTextCommandSurfaceRoot::with_identity(
        "metrics-frame",
        surface,
    )?)
}

pub(super) fn open_context_menu(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceRoot,
) -> Result<EguiTextCommandSurfaceRootOutput, Box<dyn std::error::Error>> {
    let initial = render(context, root)?;
    let mut input = egui::RawInput::default();
    initial
        .interaction_locator()
        .request_context_open()
        .expect("context menu opener is exposed by the actual root frame")
        .apply_to_raw_input_once(&mut input)
        .expect("context menu opener request is one-shot");
    Ok(render_with_input(context, root, input)?)
}

pub(super) fn assert_initial_metrics(
    root: &EguiTextCommandSurfaceRoot,
    value: &str,
    opened: &EguiTextCommandSurfaceRootOutput,
) -> crate::text_raster::PlatformTextMetricsFrame {
    assert!(opened.context_menu_record.is_some());
    let first = root.adapter.metrics.borrow().clone();
    for text in [value, "1", "検索語", "本文 ⭐️", "選択", "整形 ⭐️"] {
        assert!(first.records().iter().any(|metric| metric.text == text));
    }
    assert!(
        first
            .records()
            .iter()
            .any(|metric| metric.text.contains("⭐️") && !metric.text.contains('☆'))
    );
    first
}

pub(super) fn assert_metric_scale(root: &EguiTextCommandSurfaceRoot, scale: f32) {
    assert!(
        root.adapter
            .metrics
            .borrow()
            .records()
            .iter()
            .all(|metric| metric.scale_factor == scale)
    );
}
