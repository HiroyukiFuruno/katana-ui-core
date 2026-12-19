use katana_ui_core::molecule::command_chrome::{
    CommandChromeCapability, CommandChromeSearchAction, CommandChromeSearchEvent,
    CommandChromeSearchPresentation, CommandChromeSearchStrip, CommandChromeText,
    SearchControlCapabilities, SearchControlIconSlot, SearchControlIcons, SearchControlStrings,
    SearchResultSummaryTemplate,
};

use katana_ui_core::molecule::structured::{
    ReplaceMode, SearchControlStrip, SearchControlStripAction, SearchControlStripEvent,
    SearchNavigationDirection, SearchOptionKind, SearchReplaceScope,
};

use katana_ui_core::render_model::UiIconProps;

#[test]
fn equal_consumer_state_ids_remain_equal_and_distinct_ids_remain_distinct() {
    let first = SearchControlStrip::new("first").stable_state_id("consumer.search.shared");
    let second = SearchControlStrip::new("second").stable_state_id("consumer.search.shared");
    let other = SearchControlStrip::new("other").stable_state_id("consumer.search.other");

    assert_eq!(first.state_id(), second.state_id());
    assert_ne!(first.state_id(), other.state_id());
}

#[test]
fn query_and_replace_stay_typed_consumer_requests_without_search_execution() {
    let mut strip = CommandChromeSearchStrip::new(
        SearchControlStrip::new("legacy")
            .replace_mode(ReplaceMode::Visible)
            .replace_value("新しい値"),
        japanese_strings(),
    );

    assert_eq!(
        vec![CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::SearchQueryChanged("見出し".to_string()),
        }],
        strip.apply_action(CommandChromeSearchAction::Strip {
            action: SearchControlStripAction::SetSearchQuery("見出し".to_string()),
        })
    );
    assert_eq!(
        vec![CommandChromeSearchEvent::Strip {
            event: SearchControlStripEvent::ReplaceRequested {
                scope: SearchReplaceScope::All,
                value: "新しい値".to_string(),
            },
        }],
        strip.apply_action(CommandChromeSearchAction::Strip {
            action: SearchControlStripAction::Replace(SearchReplaceScope::All),
        })
    );
}

#[test]
fn unavailable_controls_expose_reasons_and_emit_no_operation_request() {
    let capabilities = SearchControlCapabilities {
        regex: CommandChromeCapability::unavailable("この画面では使えません"),
        replace: CommandChromeCapability::unavailable("置換は使えません"),
        navigation: CommandChromeCapability::unavailable("移動先がありません"),
        close: CommandChromeCapability::unavailable("閉じられません"),
    };
    let mut strip = CommandChromeSearchStrip::new(
        SearchControlStrip::new("legacy").replace_mode(ReplaceMode::Visible),
        japanese_strings(),
    )
    .capabilities(capabilities);

    assert_eq!(
        Some("この画面では使えません"),
        strip.capabilities_model().regex.disabled_reason()
    );
    assert!(
        strip
            .apply_action(CommandChromeSearchAction::Strip {
                action: SearchControlStripAction::ToggleSearchOption(SearchOptionKind::UseRegex),
            })
            .is_empty()
    );
    assert!(
        strip
            .apply_action(CommandChromeSearchAction::Strip {
                action: SearchControlStripAction::Navigate(SearchNavigationDirection::Next),
            })
            .is_empty()
    );
    assert!(
        strip
            .apply_action(CommandChromeSearchAction::Strip {
                action: SearchControlStripAction::Replace(SearchReplaceScope::One),
            })
            .is_empty()
    );
    assert!(
        strip
            .apply_action(CommandChromeSearchAction::RequestClose)
            .is_empty()
    );
    assert!(!strip.options_model().use_regex);
}

#[path = "command_chrome_search_contract/presentation_search_state.rs"]
mod presentation_search_state;
use presentation_search_state::japanese_strings;
