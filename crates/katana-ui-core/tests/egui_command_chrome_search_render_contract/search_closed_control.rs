use super::*;

#[test]
fn invalid_first_control_icon_fails_closed_before_later_controls_render() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let icons = SearchControlIcons::default().icon(
        SearchControlIconSlot::MatchCase,
        UiIconProps::new("not-an-svg"),
    );
    let mut strip = strip(SearchControlCapabilities::all_available()).icons(icons);
    let (_, output) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    assert!(output.is_err());
}

#[test]
fn valid_control_icon_reaches_icon_paint_layer() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let icons = SearchControlIcons::default().icon(
        SearchControlIconSlot::MatchCase,
        UiIconProps::new("<svg viewBox=\"0 0 8 8\"><path d=\"M1 1h6v6H1z\"/></svg>"),
    );
    let mut strip = strip(SearchControlCapabilities::all_available()).icons(icons);
    let (_, output) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let output = expect_output(output);
    assert!(
        output
            .artifact
            .paint_plan
            .operations
            .iter()
            .any(|operation| { operation.layer == EguiCommandChromeDrawLayer::IconTexture })
    );
}

#[test]
fn missing_search_font_fails_closed_at_query_surface() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::new(
        PlatformTextRasterConfig {
            proportional_candidates: Vec::new(),
            monospace_candidates: Vec::new(),
            emoji_candidates: Vec::new(),
            emoji_candidate_sha256: Vec::new(),
            cache_capacity: 1,
        },
        UiSvgRasterConfig::default(),
    );
    let mut strip = strip(SearchControlCapabilities::all_available());
    let (_, output) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    assert!(output.is_err());
}

#[test]
fn equivalent_raw_input_frames_produce_equal_search_artifacts() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities::all_available());

    let (_, first) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let (_, second) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let first = expect_output(first);
    let second = expect_output(second);

    assert_eq!(first.record, second.record);
    assert_eq!(first.events, second.events);
    assert_eq!(first.text_events, second.text_events);
    assert_eq!(
        first.artifact.frame_record_hash,
        second.artifact.frame_record_hash
    );
    assert_eq!(
        first.artifact.paint_plan_hash,
        second.artifact.paint_plan_hash
    );
}

#[test]
fn unavailable_search_controls_reject_actual_egui_clicks() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities {
        regex: CommandChromeCapability::unavailable("正規表現は利用できません"),
        navigation: CommandChromeCapability::unavailable("検索結果がありません"),
        ..SearchControlCapabilities::all_available()
    });
    let (_, first) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let first = expect_output(first);
    for suffix in [":use-regex", ":next"] {
        let point = first
            .record
            .controls
            .iter()
            .find(|control| control.control_id.ends_with(suffix))
            .map(|control| center(control.bounds));
        let Some(point) = point else {
            panic!("the search strip did not render {suffix}");
        };
        let _ = run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![pointer_button(point, true)],
        );
        let (_, released) = run_frame(
            &context,
            &mut adapter,
            &mut strip,
            vec![pointer_button(point, false)],
        );
        assert!(expect_output(released).events.is_empty());
    }
}

pub(super) fn strip(capabilities: SearchControlCapabilities) -> CommandChromeSearchStrip {
    CommandChromeSearchStrip::new(
        SearchControlStrip::new("検索")
            .result_position(2, Some(0))
            .replace_mode(ReplaceMode::Visible),
        strings(),
    )
    .capabilities(capabilities)
}

pub(super) fn strings() -> SearchControlStrings {
    SearchControlStrings {
        strip: text("検索"),
        query: text("検索語 ⭐️"),
        replace: text("置換後の文字列"),
        match_case: text("大文字小文字を区別"),
        whole_word: text("単語単位"),
        use_regex: text("正規表現"),
        previous: text("前へ"),
        next: text("次へ"),
        replace_one: text("置換"),
        replace_all: text("すべて置換"),
        close: text("閉じる"),
        result_summary: SearchResultSummaryTemplate {
            empty: String::new(),
            zero_results: "0 件".to_string(),
            single_result: "1 / 1".to_string(),
            indexed_result: "{active} 件目 / {count} 件".to_string(),
            count_results: "{count} 件".to_string(),
        },
    }
}

pub(super) fn text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}

pub(super) fn center(bounds: katana_ui_core::render_model::UiRect) -> egui::Pos2 {
    egui::pos2(
        bounds.x as f32 + bounds.width as f32 / 2.0,
        bounds.y as f32 + bounds.height as f32 / 2.0,
    )
}
