use super::*;

pub(in super::super) fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (
    egui::FullOutput,
    crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput,
) {
    let mut frame = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                TEST_VIEWPORT_SIZE,
            )),
            events,
            ..RawInput::default()
        },
        |ui| frame = Some(root.show_output_for_test(ui)),
    );
    output.textures_delta.clear();
    (
        output,
        frame
            .expect("root frame")
            .expect("root renders through public facade"),
    )
}

pub(in super::super) fn search_presentation(
    query_focus_request: Option<TextSurfaceFocusRequest>,
) -> EguiTextCommandSurfaceSearchPresentation {
    EguiTextCommandSurfaceSearchPresentation {
        state_id: UiStateId::new("search-focus-contract"),
        label: "Search".to_owned(),
        value: CommandChromeSearchPresentation {
            query: String::new(),
            options: SearchOptions::default(),
            result_count: None,
            active_index: None,
            replace_mode: ReplaceMode::Hidden,
            replace_value: String::new(),
            strings: search_strings(),
            capabilities: SearchControlCapabilities {
                regex: CommandChromeCapability::available(),
                replace: CommandChromeCapability::available(),
                navigation: CommandChromeCapability::available(),
                close: CommandChromeCapability::available(),
            },
            icons: SearchControlIcons::default(),
        },
        navigation_focus_scope: Default::default(),
        query_focus_request,
    }
}

#[test]
pub(in super::super) fn search_navigation_focus_scope_defaults_when_decoding_older_presentation_wire()
 {
    let mut wire = serde_json::to_value(search_presentation(None)).expect("search wire");
    wire.as_object_mut()
        .expect("search presentation object")
        .remove("navigation_focus_scope");
    let decoded: EguiTextCommandSurfaceSearchPresentation =
        serde_json::from_value(wire).expect("older presentation wire remains valid");
    assert_eq!(
        decoded.navigation_focus_scope,
        crate::molecule::command_chrome::SearchNavigationFocusScope::QueryFocused
    );
}

pub(in super::super) fn search_strings() -> SearchControlStrings {
    SearchControlStrings {
        strip: text("Search"),
        query: text(QUERY_LABEL),
        replace: text("Replace"),
        match_case: text("Match case"),
        whole_word: text("Whole word"),
        use_regex: text("Use regex"),
        previous: text("Previous"),
        next: text("Next"),
        replace_one: text("Replace"),
        replace_all: text("Replace all"),
        close: text("Close"),
        result_summary: SearchResultSummaryTemplate {
            empty: "No query".to_owned(),
            zero_results: "0".to_owned(),
            single_result: "1".to_owned(),
            indexed_result: "{active}/{count}".to_owned(),
            count_results: "{count}".to_owned(),
        },
    }
}

pub(in super::super) fn text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}

pub(in super::super) fn pointer_button(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(in super::super) fn focus_query(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    initial: &EguiTextCommandSurfacePresentation,
    style: &TextCommandSurfaceStyle,
    target: &[u8],
) -> EguiTextCommandSurfacePresentation {
    let request = TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("focus-search-query-once"),
        true,
    );
    let mut focused = initial.clone();
    focused.search = Some(search_presentation(Some(request.clone())));
    assert!(
        root.synchronize(
            EguiTextCommandSurfaceHostProjectionEncoder::token(
                2,
                target,
                focused.clone(),
                style.clone()
            )
            .expect("focus token"),
        )
        .expect("focus request synchronizes")
    );

    let _ = render(context, root, Vec::new());
    let (focus_output, focus_frame) = render(context, root, Vec::new());
    let search = focus_frame.search_record.as_ref().expect("search record");
    assert_eq!(
        search.focused_target.as_deref(),
        Some("search-focus-contract:query"),
        "the one-shot request must move actual root focus to the query target"
    );
    AccessKit::assert_focus(&focus_output, QUERY_LABEL);

    focused
}
