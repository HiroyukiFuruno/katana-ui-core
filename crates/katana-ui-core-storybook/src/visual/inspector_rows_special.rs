use super::{
    ScenarioContext, StoryExample, StorybookInteractionSpec, UiNode, is_button_page,
    is_virtualized_page, row_value, with_option_rows,
};

pub(super) fn button(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if example.page == "banner" {
        return Some(with_option_rows(
            example.page,
            vec![
                "severity: warning -> danger".to_string(),
                "density: compact -> default".to_string(),
                "actions: primary+secondary".to_string(),
                "details/dismiss: open/yes".to_string(),
            ],
        ));
    }
    if example.page == "toast-stack-manager" {
        return Some(with_option_rows(
            example.page,
            vec![
                "position: bottom -> top".to_string(),
                "max: 2 -> 4 / gap 10->16".to_string(),
                "dedup: id -> id+severity".to_string(),
                "duration/pause: 8000/off".to_string(),
            ],
        ));
    }
    None
}

pub(super) fn extra(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if is_button_page(example.page) {
        let spec = StorybookInteractionSpec::for_page(example.page);
        let variant = if scenario.screen_state.has_settings_override() {
            spec.after
        } else {
            "Filled"
        };
        let event = if scenario.screen_state.has_widget_action() {
            spec.event
        } else {
            "waiting for click"
        };
        return Some(with_option_rows(
            example.page,
            vec![
                row_value(format!("{}: {variant}", spec.option)),
                "click target: preview button".to_string(),
                "render: updates on click".to_string(),
                row_value(format!("event: {event}")),
            ],
        ));
    }
    None
}

#[path = "inspector_rows_special/tree.rs"]
mod tree;
pub(super) use tree::{feedback, overlay, panel, tree, virtualized};
