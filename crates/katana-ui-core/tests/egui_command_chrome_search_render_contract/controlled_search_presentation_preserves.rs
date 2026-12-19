use super::*;

#[test]
fn controlled_search_presentation_preserves_actual_focus_and_rejects_disabled_commands() {
    let context = egui::Context::default();
    let mut adapter = EguiCommandChromeAdapter::default();
    let mut strip = strip(SearchControlCapabilities::all_available());
    let (_, initial) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let initial = expect_output(initial);
    let query_point = center(initial.record.query.frame.content_bounds);
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(query_point, true)],
    );
    let (_, focused) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(query_point, false)],
    );
    let focused = expect_output(focused);
    let focused_id = focused
        .record
        .focused_target
        .clone()
        .expect("query pointer input must establish a KUC focus identity");

    assert!(
        strip.synchronize_presentation(CommandChromeSearchPresentation {
            query: "同期検索 ⭐️".to_string(),
            options: *strip.options_model(),
            result_count: Some(4),
            active_index: Some(1),
            replace_mode: ReplaceMode::Visible,
            replace_value: "同期置換 ⭐️".to_string(),
            strings: strings(),
            capabilities: SearchControlCapabilities::all_available(),
            icons: SearchControlIcons::default(),
        })
    );
    let (_, synchronized) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let synchronized = expect_output(synchronized);
    assert_eq!(
        synchronized.record.focused_target.as_ref(),
        Some(&focused_id)
    );
    assert_eq!(strip.query_model(), "同期検索 ⭐️");
    assert_eq!(strip.replace_value_model(), "同期置換 ⭐️");

    let (_, typed_query) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Text("追加入力 ⭐️".to_string())],
    );
    let typed_query = expect_output(typed_query);
    assert!(typed_query.events.iter().any(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged(value)
        } if value.contains("同期検索 ⭐️") && value.contains("追加入力 ⭐️")
    )));

    let replace_point = center(
        typed_query
            .record
            .replace
            .as_ref()
            .expect("controlled replace input must render")
            .frame
            .content_bounds,
    );
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(replace_point, true)],
    );
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(replace_point, false)],
    );
    let (_, typed_replace) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![egui::Event::Text("実入力 ⭐️".to_string())],
    );
    let typed_replace = expect_output(typed_replace);
    assert!(typed_replace.events.iter().any(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::ReplaceValueChanged(value)
        } if value.contains("実入力 ⭐️")
    )));

    assert!(
        strip.synchronize_presentation(CommandChromeSearchPresentation {
            query: strip.query_model().to_string(),
            options: *strip.options_model(),
            result_count: strip.result_count_model(),
            active_index: strip.active_index_model(),
            replace_mode: strip.replace_mode_model(),
            replace_value: strip.replace_value_model().to_string(),
            strings: strings(),
            capabilities: SearchControlCapabilities {
                regex: CommandChromeCapability::unavailable("unsupported"),
                ..SearchControlCapabilities::all_available()
            },
            icons: SearchControlIcons::default(),
        })
    );
    let (_, disabled) = run_frame(&context, &mut adapter, &mut strip, Vec::new());
    let disabled = expect_output(disabled);
    let regex = control_point(&disabled, ":use-regex");
    let _ = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(regex, true)],
    );
    let (_, released) = run_frame(
        &context,
        &mut adapter,
        &mut strip,
        vec![pointer_button(regex, false)],
    );
    assert!(expect_output(released).events.is_empty());
}

pub(super) fn run_frame(
    context: &egui::Context,
    adapter: &mut EguiCommandChromeAdapter,
    strip: &mut CommandChromeSearchStrip,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    Result<
        EguiCommandChromeSearchOutput,
        katana_ui_core::egui::command_chrome::EguiCommandChromeError,
    >,
) {
    let (mut frame, output) = run_frame_preserving_textures(context, adapter, strip, events);
    frame.textures_delta.clear();
    (frame, output)
}
