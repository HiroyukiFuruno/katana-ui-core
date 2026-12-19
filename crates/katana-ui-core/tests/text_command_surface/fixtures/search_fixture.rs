use super::*;

pub fn search_fixture(disable_regex: bool) -> CommandChromeSearchStrip {
    let strip = SearchControlStrip::new("検索と置換")
        .stable_state_id("storybook.command-chrome.search")
        .query("日本語 ⭐️")
        .replace_mode(ReplaceMode::Visible)
        .replace_value("置換後 ⭐️")
        .options(SearchOptions::default())
        .result_position(SEARCH_RESULT_COUNT, Some(SEARCH_ACTIVE_RESULT));
    let regex = if disable_regex {
        CommandChromeCapability::unavailable("regex capability unavailable")
    } else {
        CommandChromeCapability::available()
    };
    CommandChromeSearchStrip::new(strip, strings()).capabilities(SearchControlCapabilities {
        regex,
        replace: CommandChromeCapability::available(),
        navigation: CommandChromeCapability::available(),
        close: CommandChromeCapability::available(),
    })
}

pub fn search_presentation() -> CommandChromeSearchPresentation {
    CommandChromeSearchPresentation {
        query: "同期検索 ⭐️".to_string(),
        options: SearchOptions::default(),
        result_count: Some(SEARCH_RESULT_COUNT),
        active_index: Some(SEARCH_ACTIVE_RESULT),
        replace_mode: ReplaceMode::Visible,
        replace_value: "同期置換 ⭐️".to_string(),
        strings: strings(),
        capabilities: SearchControlCapabilities {
            regex: CommandChromeCapability::available(),
            replace: CommandChromeCapability::available(),
            navigation: CommandChromeCapability::available(),
            close: CommandChromeCapability::available(),
        },
        icons: SearchControlIcons::default(),
    }
}

pub fn search_style() -> EguiCommandChromeSearchStyle {
    let input_raster =
        TextSurfaceRasterStyle::new(raster_style().font, TEXT_RGBA, TEXT_LINE_HEIGHT_PX);
    EguiCommandChromeSearchStyle {
        input_raster,
        input_paint: TextSurfacePaintStyle {
            background_rgba: INPUT_BACKGROUND_RGBA,
            gutter_background_rgba: INPUT_BACKGROUND_RGBA,
            gutter_paints: Vec::new(),
            selection_rgba: SELECTION_COLOR,
            preedit_rgba: PREEDIT_RGBA,
            caret_rgba: CARET_RGBA,
            annotation_paints: Vec::new(),
        },
        input_width_px: INPUT_WIDTH_PX,
        input_height_px: INPUT_HEIGHT_PX,
        gap_px: INPUT_GAP_PX,
        control_padding_px: CONTROL_PADDING_PX,
        active_control_rgba: ACTIVE_CONTROL_RGBA,
    }
}

pub fn text_surface_fixture() -> TextSurface {
    let text = "一行目: 日本語 ⭐️\n二行目: IME と selection\n三行目: gutter と annotation\n四行目: scroll target\n五行目: platform text raster\n六行目: KUC shared surface\n七行目: copied state\n八行目: history request\n九行目: context target\n十行目: accessibility text run\n十一行目: deterministic artifact\n十二行目: no fallback glyph\n十三行目: scrollable content";
    TextSurface::new(
        TextSurfaceProps::new(
            TextArea::new("storybook.text-surface")
                .stable_state_id("storybook.text-surface")
                .value(text),
            UiTextSpan::emoji_marked_spans(text, Default::default()),
            TextSurfaceViewport::new(0, 0, SURFACE_WIDTH as u32, SURFACE_HEIGHT as u32),
        )
        .accessibility_label("TextSurface story")
        .annotation(TextSurfaceAnnotation::new(
            "storybook-annotation",
            katana_ui_core::text_selection::UiTextSelectionRange::new(
                ANNOTATION_START,
                ANNOTATION_END,
            ),
            "storybook-annotation",
            TextSurfaceAnnotationStyle::Underline,
        ))
        .gutter(storybook_gutter()),
    )
}

pub const fn script_line_height() -> f32 {
    SURFACE_LINE_HEIGHT_PX
}

pub(super) fn storybook_gutter() -> TextSurfaceGutter {
    let mut gutter = TextSurfaceGutter::new(GUTTER_WIDTH);
    for logical_row in 0..STORY_LINE_COUNT {
        let label = logical_row.saturating_add(FIRST_DISPLAY_LINE).to_string();
        let row = match logical_row {
            0 => TextSurfaceGutterRow::new(logical_row, label).visual_role("active"),
            1 => TextSurfaceGutterRow::new(logical_row, label).visual_role("default"),
            2 => TextSurfaceGutterRow::new(logical_row, label).visual_role("marked"),
            _ => TextSurfaceGutterRow::new(logical_row, label),
        };
        gutter.rows.push(row);
    }
    gutter
}

pub(super) fn strings() -> SearchControlStrings {
    let text = |visible: &str| CommandChromeText::new(visible, visible, format!("{visible} ⭐️"));
    SearchControlStrings {
        strip: text("検索と置換"),
        query: text("検索"),
        replace: text("置換"),
        match_case: text("大文字小文字"),
        whole_word: text("単語全体"),
        use_regex: text("正規表現"),
        previous: text("前へ"),
        next: text("次へ"),
        replace_one: text("置換"),
        replace_all: text("すべて置換"),
        close: text("閉じる"),
        result_summary: SearchResultSummaryTemplate {
            empty: String::new(),
            zero_results: "0".to_string(),
            single_result: "1 / 1".to_string(),
            indexed_result: "{active} / {count}".to_string(),
            count_results: "{count}".to_string(),
        },
    }
}
