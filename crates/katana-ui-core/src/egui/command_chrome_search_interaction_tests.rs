use super::query_key_events;
use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchAction, CommandChromeSearchEvent,
    CommandChromeSearchStrip, CommandChromeText, SearchControlCapabilities, SearchControlStrings,
    SearchNavigationFocusScope, SearchResultSummaryTemplate,
};
use crate::molecule::structured::{SearchControlStrip, SearchControlStripAction};

fn text(value: &str) -> CommandChromeText {
    CommandChromeText::new(value, value, value)
}

fn strings() -> SearchControlStrings {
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
            empty: String::new(),
            zero_results: "0".to_owned(),
            single_result: "1".to_owned(),
            indexed_result: "{active}/{count}".to_owned(),
            count_results: "{count}".to_owned(),
        },
    }
}

#[test]
fn focused_query_ignores_a_pressed_non_search_key_before_routing_escape() {
    let context = egui::Context::default();
    let mut strip = CommandChromeSearchStrip::new(SearchControlStrip::new("Search"), strings());
    let mut events = None;
    let mut key_was_visible = false;

    let mut output = context.run_ui(
        egui::RawInput {
            events: vec![
                egui::Event::Copy,
                egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::default(),
                },
                egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..egui::RawInput::default()
        },
        |ui| {
            key_was_visible = ui.input(|input| {
                input.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: egui::Key::A,
                            pressed: true,
                            ..
                        }
                    )
                })
            });
            events = Some(query_key_events(ui, &mut strip, true, false, false));
        },
    );
    output.textures_delta.clear();

    assert!(key_was_visible);
    assert_eq!(
        events.expect("query key route ran"),
        [CommandChromeSearchEvent::CloseRequested]
    );
}

#[test]
fn focused_query_routes_repeated_arrow_navigation_without_text_input() {
    let context = egui::Context::default();
    let mut strip = CommandChromeSearchStrip::new(SearchControlStrip::new("Search"), strings());
    let mut events = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            events: [egui::Key::ArrowUp, egui::Key::ArrowDown, egui::Key::ArrowUp]
                .into_iter()
                .map(|key| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::default(),
                })
                .collect(),
            ..egui::RawInput::default()
        },
        |ui| {
            events = query_key_events(ui, &mut strip, true, false, false);
        },
    );
    output.textures_delta.clear();
    assert_eq!(3, events.len());
    assert!(events.iter().all(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: crate::molecule::structured::SearchControlStripEvent::SearchNavigationRequested { .. }
        }
    )));
}

#[test]
fn any_text_input_scope_routes_only_enter_with_enabled_matches() {
    let context = egui::Context::default();
    let mut strip = focused_navigation_strip(SearchControlCapabilities::default(), 2);
    let events = navigation_events(
        &context,
        &mut strip,
        [
            (egui::Key::Enter, false),
            (egui::Key::Enter, true),
            (egui::Key::ArrowDown, false),
            (egui::Key::Escape, false),
        ],
    );
    assert_eq!(
        events.len(),
        2,
        "only Enter and Shift+Enter may escape Find focus"
    );
    assert!(events.iter().all(|event| matches!(
        event,
        CommandChromeSearchEvent::Strip {
            event: crate::molecule::structured::SearchControlStripEvent::SearchNavigationRequested { .. }
        }
    )));

    for (count, capabilities) in [
        (0, SearchControlCapabilities::default()),
        (
            2,
            SearchControlCapabilities {
                navigation: CommandChromeCapability::unavailable("disabled"),
                ..SearchControlCapabilities::default()
            },
        ),
    ] {
        let mut strip = focused_navigation_strip(capabilities, count);
        let actual = navigation_events(&context, &mut strip, [(egui::Key::Enter, false)]);
        assert!(actual.is_empty());
    }
}

fn focused_navigation_strip(
    capabilities: SearchControlCapabilities,
    result_count: usize,
) -> CommandChromeSearchStrip {
    let mut strip = CommandChromeSearchStrip::new(SearchControlStrip::new("Search"), strings())
        .capabilities(capabilities);
    assert!(
        strip.synchronize_navigation_focus_scope(SearchNavigationFocusScope::AnyTextInputFocused)
    );
    let _ = strip.apply_action(CommandChromeSearchAction::Strip {
        action: SearchControlStripAction::SetResultPosition {
            result_count,
            active_index: (result_count > 0).then_some(0),
        },
    });
    strip
}

fn navigation_events<const COUNT: usize>(
    context: &egui::Context,
    strip: &mut CommandChromeSearchStrip,
    keys: [(egui::Key, bool); COUNT],
) -> Vec<CommandChromeSearchEvent> {
    let mut events = Vec::new();
    let mut output = context.run_ui(
        egui::RawInput {
            events: keys
                .into_iter()
                .map(|(key, shift)| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers {
                        shift,
                        ..egui::Modifiers::NONE
                    },
                })
                .collect(),
            ..egui::RawInput::default()
        },
        |ui| events = query_key_events(ui, strip, false, true, false),
    );
    output.textures_delta.clear();
    events
}
