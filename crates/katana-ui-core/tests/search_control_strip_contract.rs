use katana_ui_core::atom::Text;

use katana_ui_core::molecule::{
    CommandPalette, CommandResultRow, ReplaceMode, SearchControlStrip, SearchControlStripAction,
    SearchControlStripEvent, SearchNavigationDirection, SearchOptionKind, SearchOptions,
    SearchReplaceScope,
};

use katana_ui_core::render_model::{UiNodeKind, UiSearchReplaceMode, UiTree};

#[test]
fn render_exposes_result_summary_tooltips_and_replace_state() {
    let tree = UiTree::new(
        SearchControlStrip::new("Search controls")
            .query("katana")
            .options(SearchOptions {
                match_case: true,
                whole_word: false,
                use_regex: true,
            })
            .result_position(0, None)
            .replace_mode(ReplaceMode::Disabled)
            .replace_value("blade"),
    );
    let root = tree.root();

    assert_eq!(UiNodeKind::SearchControlStrip, root.kind());
    assert_eq!("katana", root.props().search_control.query);
    assert!(root.props().search_control.match_case);
    assert!(root.props().search_control.use_regex);
    assert_eq!("0 results", root.props().search_control.result_summary);
    assert_eq!(
        UiSearchReplaceMode::Disabled,
        root.props().search_control.replace_mode
    );
    assert!(root.children().iter().any(|it| {
        it.children()
            .iter()
            .any(|child| child.kind() == UiNodeKind::Tooltip)
    }));
    assert!(
        root.children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::Input && it.props().disabled)
    );
}

#[test]
fn zero_results_disable_navigation_buttons_without_search_logic() {
    let tree = UiTree::new(SearchControlStrip::new("Search controls").result_position(0, None));
    let root = tree.root();

    for label in ["Previous result", "Next result"] {
        assert!(
            root.children()
                .iter()
                .any(|it| it.props().label == label && it.props().disabled),
            "{label} should be disabled when there are no consumer-provided results"
        );
    }
}

#[test]
fn search_control_and_command_palette_state_ids_are_independent() {
    let search = UiTree::new(SearchControlStrip::new("Search controls"));
    let command = UiTree::new(
        CommandPalette::new("Commands").result_row(CommandResultRow::new("open", "Open")),
    );

    assert_ne!(
        search.root().props().state_id,
        command.root().props().state_id
    );
}

#[test]
fn search_control_accessors_and_custom_child_preserve_owned_state() {
    let strip = SearchControlStrip::new("Search controls")
        .query("needle")
        .replace_mode(ReplaceMode::Visible)
        .replace_value("replacement")
        .child(Text::new("Consumer status"));
    let state_id = strip.state_id().clone();

    assert_eq!("needle", strip.query_model());
    assert_eq!(ReplaceMode::Visible, strip.replace_mode_model());
    assert_eq!("replacement", strip.replace_value_model());

    let tree = UiTree::new(strip);
    assert_eq!(state_id, tree.root().props().state_id);
    assert!(
        tree.root()
            .children()
            .iter()
            .any(|child| child.props().label == "Consumer status")
    );
}

#[path = "search_control_strip_contract/typed_emits_result.rs"]
mod typed_emits_result;
