use super::query_key_events;

use crate::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchAction, CommandChromeSearchEvent,
    CommandChromeSearchStrip, CommandChromeText, SearchControlCapabilities, SearchControlStrings,
    SearchNavigationFocusScope, SearchResultSummaryTemplate,
};

use crate::molecule::structured::{SearchControlStrip, SearchControlStripAction};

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

#[path = "command_chrome_search_interaction_tests/text_focused_query.rs"]
mod text_focused_query;
use text_focused_query::strings;
