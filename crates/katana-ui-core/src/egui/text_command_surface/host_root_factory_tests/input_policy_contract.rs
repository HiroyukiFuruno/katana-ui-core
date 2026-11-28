const TEST_VIEWPORT_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

use super::*;
use crate::atom::{TextAreaEvent, TextAreaNewlineKey, TextAreaSubmitKey, TextAreaTabBehavior};
use crate::egui::text_command_surface::{
    EguiTextCommandSurfaceSearchPresentation, SearchNavigationFocusScope,
};
use crate::molecule::command_chrome::{
    CommandChromeSearchPresentation, CommandChromeText, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};
use crate::molecule::structured::{ReplaceMode, SearchOptions};
use crate::render_model::UiStateId;
use crate::text_surface::{
    TextSurfaceEvent, TextSurfaceFocusRequest, TextSurfaceFocusRequestToken,
    TextSurfaceInputPolicyPresentation,
};

#[test]
fn public_root_preserves_controlled_enter_newline_policy_across_retain_and_sync() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let target = b"input-policy-contract";
    let mut initial = presentation();
    initial.text.value = "seed".to_owned();
    initial.text.selection_start = 0;
    initial.text.selection_end = initial.text.value.len();
    initial.text.input_policy = document_newline_policy();
    initial.text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("input-policy-document-focus"),
        true,
    ));
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(
                1,
                target,
                initial.clone(),
                style.clone(),
            )
            .expect("retain token"),
        )
        .expect("retain root");

    let _ = render(&context, &mut root, Vec::new());
    let _ = render(&context, &mut root, Vec::new());
    let retained = render(&context, &mut root, vec![enter_key()]);
    assert_newline_without_submit(&retained.evidence_text.events);

    let mut synchronized = initial;
    synchronized.text.value = "sync".to_owned();
    synchronized.text.selection_start = 0;
    synchronized.text.selection_end = synchronized.text.value.len();
    assert!(
        root.synchronize(
            EguiTextCommandSurfaceHostProjectionEncoder::token(2, target, synchronized, style)
                .expect("synchronized token"),
        )
        .expect("synchronize root")
    );
    let _ = render(&context, &mut root, Vec::new());
    let synchronized = render(&context, &mut root, vec![enter_key()]);
    assert_newline_without_submit(&synchronized.evidence_text.events);
}

#[test]
fn search_navigation_enter_does_not_leak_to_a_focused_document_without_ordered_input() {
    let context = egui::Context::default();
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let target = b"search-navigation-suppression";
    let mut initial = presentation();
    initial.text.value = "seed".to_owned();
    initial.text.selection_start = 0;
    initial.text.selection_end = initial.text.value.len();
    initial.text.input_policy = TextSurfaceInputPolicyPresentation {
        submit_key: TextAreaSubmitKey::Enter,
        newline_key: TextAreaNewlineKey::Enter,
        tab_behavior: TextAreaTabBehavior::MoveFocus,
    };
    initial.text.focus_request = Some(TextSurfaceFocusRequest::new(
        TextSurfaceFocusRequestToken::new("search-navigation-document-focus"),
        true,
    ));
    initial.search = Some(non_query_enter_search_presentation());
    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(1, target, initial, style)
                .expect("retain token"),
        )
        .expect("retain root");

    let _ = render(&context, &mut root, Vec::new());
    let _ = render(&context, &mut root, Vec::new());
    let output = render(&context, &mut root, vec![enter_key()]);

    assert!(
        !output.evidence_text.events.iter().any(|event| matches!(
            event,
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) if value != "seed"
        )),
        "search navigation Enter must not insert a document newline"
    );
    assert!(
        !output
            .evidence_text
            .events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Submit(_)))),
        "search navigation Enter must not emit document Submit"
    );
}

fn non_query_enter_search_presentation() -> EguiTextCommandSurfaceSearchPresentation {
    EguiTextCommandSurfaceSearchPresentation {
        state_id: UiStateId::new("search-navigation-suppression"),
        label: "Search".to_owned(),
        value: CommandChromeSearchPresentation {
            query: "needle".to_owned(),
            options: SearchOptions::default(),
            result_count: Some(2),
            active_index: Some(0),
            replace_mode: ReplaceMode::Hidden,
            replace_value: String::new(),
            strings: SearchControlStrings {
                strip: search_text("Search"),
                query: search_text("Query"),
                replace: search_text("Replace"),
                match_case: search_text("Match case"),
                whole_word: search_text("Whole word"),
                use_regex: search_text("Regex"),
                previous: search_text("Previous"),
                next: search_text("Next"),
                replace_one: search_text("Replace one"),
                replace_all: search_text("Replace all"),
                close: search_text("Close"),
                result_summary: SearchResultSummaryTemplate {
                    empty: "0".to_owned(),
                    zero_results: "0".to_owned(),
                    single_result: "1".to_owned(),
                    indexed_result: "{active}/{count}".to_owned(),
                    count_results: "{count}".to_owned(),
                },
            },
            capabilities: Default::default(),
            icons: SearchControlIcons::default(),
        },
        navigation_focus_scope: SearchNavigationFocusScope::AnyTextInputFocused,
        query_focus_request: None,
    }
}

fn search_text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}

fn document_newline_policy() -> TextSurfaceInputPolicyPresentation {
    TextSurfaceInputPolicyPresentation {
        submit_key: TextAreaSubmitKey::Disabled,
        newline_key: TextAreaNewlineKey::Enter,
        tab_behavior: TextAreaTabBehavior::MoveFocus,
    }
}

fn enter_key() -> egui::Event {
    egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn render(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> crate::egui::text_command_surface::EguiTextCommandSurfaceRootOutput {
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
    frame
        .expect("root frame")
        .expect("root renders through public facade")
}

fn assert_newline_without_submit(events: &[TextSurfaceEvent]) {
    assert!(events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::KeyInput(key)) if key.key == crate::atom::TextAreaKey::Enter
    )));
    assert!(events.iter().any(|event| matches!(
        event,
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(value)) if value == "\n"
    )));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, TextSurfaceEvent::TextArea(TextAreaEvent::Submit(_)))),
        "document Enter policy must not produce a submit event"
    );
}
