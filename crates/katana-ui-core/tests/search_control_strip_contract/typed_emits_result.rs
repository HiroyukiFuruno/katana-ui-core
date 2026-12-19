use super::*;

#[test]
fn query_change_emits_typed_event_without_running_search() {
    let mut strip = SearchControlStrip::new("Search controls");
    let events = strip.apply_action(SearchControlStripAction::SetSearchQuery(
        "heading".to_string(),
    ));

    assert_eq!("heading", strip.query_model());
    assert_eq!(
        vec![SearchControlStripEvent::SearchQueryChanged(
            "heading".to_string()
        )],
        events
    );
}

#[test]
fn option_toggle_updates_typed_options_and_event() {
    let mut strip = SearchControlStrip::new("Search controls");
    let events = strip.apply_action(SearchControlStripAction::ToggleSearchOption(
        SearchOptionKind::UseRegex,
    ));

    assert!(strip.options_model().use_regex);
    assert_eq!(
        vec![SearchControlStripEvent::SearchOptionChanged {
            option: SearchOptionKind::UseRegex,
            enabled: true
        }],
        events
    );
}

#[test]
fn every_search_option_and_result_summary_branch_is_typed() {
    let mut strip = SearchControlStrip::new("Search controls");
    for option in [
        SearchOptionKind::MatchCase,
        SearchOptionKind::WholeWord,
        SearchOptionKind::UseRegex,
    ] {
        assert!(matches!(
            strip
                .apply_action(SearchControlStripAction::ToggleSearchOption(option))
                .as_slice(),
            [SearchControlStripEvent::SearchOptionChanged { enabled: true, .. }]
        ));
    }
    assert!(strip.options_model().match_case);
    assert!(strip.options_model().whole_word);
    assert!(strip.options_model().use_regex);

    assert_eq!(
        "1 / 1",
        SearchControlStrip::new("One")
            .result_position(1, None)
            .result_summary_model()
    );
    assert_eq!(
        "4 results",
        SearchControlStrip::new("Many")
            .result_position(4, None)
            .result_summary_model()
    );
    assert_eq!(
        "",
        SearchControlStrip::new("Unknown").result_summary_model()
    );
}

#[test]
fn navigation_emits_request_without_computing_result() {
    let mut strip = SearchControlStrip::new("Search controls").result_position(10, Some(2));
    let events = strip.apply_action(SearchControlStripAction::Navigate(
        SearchNavigationDirection::Next,
    ));

    assert_eq!(
        vec![SearchControlStripEvent::SearchNavigationRequested {
            direction: SearchNavigationDirection::Next
        }],
        events
    );
    assert_eq!("3 / 10", strip.result_summary_model());
}

#[test]
fn replace_hidden_ignores_replace_action_and_visible_emits_request() {
    let mut hidden = SearchControlStrip::new("Search controls")
        .replace_mode(ReplaceMode::Hidden)
        .replace_value("new");
    assert!(
        hidden
            .apply_action(SearchControlStripAction::Replace(SearchReplaceScope::All))
            .is_empty()
    );

    let mut visible = SearchControlStrip::new("Search controls")
        .replace_mode(ReplaceMode::Visible)
        .replace_value("new");
    assert_eq!(
        vec![SearchControlStripEvent::ReplaceRequested {
            scope: SearchReplaceScope::All,
            value: "new".to_string()
        }],
        visible.apply_action(SearchControlStripAction::Replace(SearchReplaceScope::All))
    );
}

#[test]
fn replace_configuration_and_result_position_emit_typed_state_changes() {
    let mut strip = SearchControlStrip::new("Search controls");

    assert_eq!(
        vec![SearchControlStripEvent::ReplaceModeChanged(
            ReplaceMode::Visible
        )],
        strip.apply_action(SearchControlStripAction::SetReplaceMode(
            ReplaceMode::Visible
        ))
    );
    assert_eq!(
        vec![SearchControlStripEvent::ReplaceValueChanged(
            "replacement".to_string()
        )],
        strip.apply_action(SearchControlStripAction::SetReplaceValue(
            "replacement".to_string()
        ))
    );
    assert_eq!(
        vec![SearchControlStripEvent::SearchResultPositionChanged {
            result_count: 4,
            active_index: Some(3)
        }],
        strip.apply_action(SearchControlStripAction::SetResultPosition {
            result_count: 4,
            active_index: Some(3)
        })
    );
    assert_eq!(
        vec![SearchControlStripEvent::SearchNavigationRequested {
            direction: SearchNavigationDirection::Previous
        }],
        strip.apply_action(SearchControlStripAction::Navigate(
            SearchNavigationDirection::Previous
        ))
    );
    assert_eq!("4 / 4", strip.result_summary_model());
}
