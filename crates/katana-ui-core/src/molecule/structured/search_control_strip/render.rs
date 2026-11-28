use super::{ReplaceMode, SearchControlStrip, SearchOptionKind};
use crate::atom::{Button, Text};
use crate::molecule::SearchBox;
use crate::render_model::{
    UiNode, UiNodeKind, UiSearchControlProps, UiTextEntryProps, UiVisualRole,
};

pub(super) fn render(value: SearchControlStrip) -> UiNode {
    let result_summary = value.result_summary_model();
    let mut node = render_base(&value, result_summary.clone());
    if value.replace_mode != ReplaceMode::Hidden {
        node = node
            .child(replace_input(&value))
            .child(replace_button("Replace", value.replace_mode))
            .child(replace_button("Replace all", value.replace_mode));
    }
    for child in value.children {
        node = node.child(child);
    }
    node
}

fn render_base(value: &SearchControlStrip, result_summary: String) -> UiNode {
    let props = UiSearchControlProps {
        query: value.query.clone(),
        match_case: value.options.match_case,
        whole_word: value.options.whole_word,
        use_regex: value.options.use_regex,
        result_count: value.result_count,
        active_index: value.active_index,
        result_summary: result_summary.clone(),
        replace_mode: value.replace_mode.into(),
        replace_value: value.replace_value.clone(),
    };
    UiNode::from_state(
        UiNodeKind::SearchControlStrip,
        value.label.clone(),
        value.state_id.clone(),
    )
    .search_control(props)
    .visual_role(UiVisualRole::Control)
    .accessibility_label("Search controls")
    .child(SearchBox::new("Search query").value(value.query.clone()))
    .child(option_button(
        SearchOptionKind::MatchCase,
        value.options.match_case,
    ))
    .child(option_button(
        SearchOptionKind::WholeWord,
        value.options.whole_word,
    ))
    .child(option_button(
        SearchOptionKind::UseRegex,
        value.options.use_regex,
    ))
    .child(navigation_button(
        "Previous result",
        "Previous search result",
        value.result_count,
    ))
    .child(navigation_button(
        "Next result",
        "Next search result",
        value.result_count,
    ))
    .child(Text::new(result_summary))
}

fn option_button(kind: SearchOptionKind, enabled: bool) -> UiNode {
    let label = option_label(kind);
    UiNode::from(Button::new(label))
        .checked(enabled)
        .accessibility_label(format!("{label} search option"))
        .child(UiNode::new(UiNodeKind::Tooltip, format!("{label} option")))
}

fn replace_input(value: &SearchControlStrip) -> UiNode {
    UiNode::new(UiNodeKind::Input, "Replace value")
        .text_entry(UiTextEntryProps::default())
        .disabled(value.replace_mode == ReplaceMode::Disabled)
        .accessibility_label("Replace value")
}

fn replace_button(label: &'static str, mode: ReplaceMode) -> UiNode {
    UiNode::from(Button::new(label))
        .disabled(mode == ReplaceMode::Disabled)
        .accessibility_label(label)
}

fn navigation_button(
    label: &'static str,
    accessibility: &'static str,
    count: Option<usize>,
) -> UiNode {
    UiNode::from(Button::new(label))
        .disabled(count == Some(0))
        .accessibility_label(accessibility)
}

fn option_label(kind: SearchOptionKind) -> &'static str {
    match kind {
        SearchOptionKind::MatchCase => "Match case",
        SearchOptionKind::WholeWord => "Whole word",
        SearchOptionKind::UseRegex => "Use regex",
    }
}
