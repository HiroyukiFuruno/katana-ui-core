use super::*;

#[test]
fn ui_rect_rounds_position_and_size_while_clamping_negative_size() {
    let rect = egui::Rect::from_min_max(egui::pos2(1.6, 2.4), egui::pos2(4.4, 1.9));
    let converted = ui_rect(rect);
    assert_eq!(converted.x, 2);
    assert_eq!(converted.y, 2);
    assert_eq!(converted.width, 3);
    assert_eq!(converted.height, 0);
}

#[test]
fn metrics_frame_rejects_a_non_positive_platform_scale_before_rendering() {
    let adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("default text raster configuration");

    let error = begin_metrics_frame(&adapter, 0.0)
        .expect_err("zero platform scale must fail closed before child rendering");

    assert!(matches!(
        error,
        EguiTextCommandSurfaceError::Text(EguiTextSurfaceError::Raster(
            crate::text_raster::PlatformTextRasterError::NonFiniteLayoutExtent
        ))
    ));
}

#[test]
fn root_composition_propagates_a_real_text_surface_raster_failure() {
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("default text raster configuration");
    let mut props = TextSurfaceProps::new(
        TextArea::new("missing-font-root").value("本文"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    props.accessibility_label = "missing font root".to_owned();
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(props));
    let mut style = TextCommandSurfaceStyle::standard().expect("standard root style");
    style.text_raster.font.size = f32::NAN;
    let context = egui::Context::default();
    let mut result = None;

    crate::egui::run_ui_discard(
        &context,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 180.0),
            )),
            ..egui::RawInput::default()
        },
        |ui| result = Some(adapter.show(ui, &mut surface, &style)),
    );

    let error = result
        .expect("root composition result")
        .expect_err("non-finite text style must fail closed");
    assert!(
        matches!(&error, EguiTextCommandSurfaceError::Text(_)),
        "unexpected root composition error: {error:?}"
    );
}

#[test]
fn root_composition_propagates_a_real_search_surface_raster_failure() {
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("default text raster configuration");
    let props = TextSurfaceProps::new(
        TextArea::new("missing-font-search").value("本文"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(props));
    surface.search = Some(CommandChromeSearchStrip::new(
        SearchControlStrip::new("Search"),
        search_strings(),
    ));
    let mut style = TextCommandSurfaceStyle::standard().expect("standard root style");
    style.chrome_raster.font.size = f32::NAN;
    let context = egui::Context::default();
    let mut result = None;

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(adapter.show(ui, &mut surface, &style));
    });

    assert!(matches!(
        result.expect("root composition result"),
        Err(EguiTextCommandSurfaceError::Chrome(_))
    ));
}

#[test]
fn root_composition_propagates_a_real_search_query_raster_failure() {
    const OVERSIZED_SEARCH_QUERY_LENGTH: usize = 2048;
    let mut adapter = EguiTextCommandSurfaceAdapter::with_text_raster_config(
        crate::text_raster::PlatformTextRasterConfig::default(),
    )
    .expect("default text raster configuration");
    let props = TextSurfaceProps::new(
        TextArea::new("oversized-search-query").value("本文"),
        Vec::new(),
        TextSurfaceViewport::new(0, 0, 320, 180),
    );
    let mut surface = EguiTextCommandSurface::new(TextSurface::new(props));
    surface.search = Some(CommandChromeSearchStrip::new(
        SearchControlStrip::new("Search").query("W".repeat(OVERSIZED_SEARCH_QUERY_LENGTH)),
        search_strings(),
    ));
    let style = TextCommandSurfaceStyle::standard().expect("standard root style");
    let context = egui::Context::default();
    let mut result = None;

    crate::egui::run_ui_discard(&context, egui::RawInput::default(), |ui| {
        result = Some(adapter.show(ui, &mut surface, &style));
    });

    assert!(matches!(
        result.expect("root composition result"),
        Err(EguiTextCommandSurfaceError::Chrome(_))
    ));
}

pub(super) fn search_strings() -> SearchControlStrings {
    let text = |value| CommandChromeText::new(value, value, value);
    SearchControlStrings {
        strip: text("Search"),
        query: text("Query"),
        replace: text("Replace"),
        match_case: text("Match case"),
        whole_word: text("Whole word"),
        use_regex: text("Regex"),
        previous: text("Previous"),
        next: text("Next"),
        replace_one: text("Replace"),
        replace_all: text("Replace all"),
        close: text("Close"),
        result_summary: SearchResultSummaryTemplate {
            empty: "None".to_owned(),
            zero_results: "0".to_owned(),
            single_result: "1".to_owned(),
            indexed_result: "{active}/{count}".to_owned(),
            count_results: "{count}".to_owned(),
        },
    }
}
