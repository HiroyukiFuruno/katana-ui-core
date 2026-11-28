pub(super) use super::inspector_row_text::ROW_MAX_CHARS;
use super::inspector_row_text::row_value;
use super::interaction_spec::StorybookInteractionSpec;
use super::render_context::ScenarioContext;
use super::storybook_ui_option_contract;
use crate::catalog::StoryExample;

#[path = "inspector_rows_fit.rs"]
mod inspector_rows_fit;
use katana_ui_core::render_model::UiNode;

const INSPECTOR_ROW_GROUP_COUNT: usize = 4;
#[path = "inspector_rows_special.rs"]
mod inspector_rows_special;

pub(super) fn settings_rows(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Vec<String> {
    inspector_rows_special::tree(node, example, scenario)
        .or_else(|| inspector_rows_special::panel(node, example, scenario))
        .or_else(|| inspector_rows_special::virtualized(node, example, scenario))
        .or_else(|| inspector_rows_special::overlay(node, example, scenario))
        .or_else(|| inspector_rows_special::feedback(node, example, scenario))
        .or_else(|| inspector_rows_special::button(node, example, scenario))
        .or_else(|| inspector_rows_special::extra(node, example, scenario))
        .unwrap_or_else(|| default_settings_rows(example, scenario))
}

fn default_settings_rows(example: &StoryExample, scenario: ScenarioContext<'_>) -> Vec<String> {
    let spec = StorybookInteractionSpec::for_page(example.page);
    storybook_ui_option_contract::settings_rows_for(example.page)
        .into_iter()
        .map(|row| {
            if row.starts_with(spec.option) && scenario.screen_state.has_settings_override() {
                let setting = if is_binary_choice_page(example.page) {
                    format!("option.{}", spec.option)
                } else {
                    spec.option.to_string()
                };
                return row_value(format!("{setting}: active -> {}", spec.after));
            }
            let display_row = if is_binary_choice_page(example.page) {
                format!("option.{row}")
            } else {
                row
            };
            row_value(display_row)
        })
        .collect()
}

fn with_option_rows(page: &str, rows: Vec<String>) -> Vec<String> {
    let mut output = rows;
    for row in storybook_ui_option_contract::settings_rows_for(page) {
        let setting = row.split_once(':').map_or(row.as_str(), |(it, _)| it);
        if output.iter().any(|it| it.contains(setting)) {
            continue;
        }
        output.push(row_value(row));
    }
    output
}

pub(super) fn settings_title(example: &StoryExample) -> &'static str {
    if example.page == "tree-view" {
        return "Tree settings";
    }
    if example.page == "context-menu" {
        return "ContextMenu settings";
    }
    if example.page == "panel" {
        return "Panel settings";
    }
    "Settings"
}

pub(super) fn state_rows(
    node: &UiNode,
    scenario: ScenarioContext<'_>,
) -> [String; INSPECTOR_ROW_GROUP_COUNT] {
    let props = node.props();
    if scenario.selected_page == "text-area" {
        return [
            row_value(format!("state: {}", props.state_id.as_str())),
            row_value(format!("value len: {}", props.interaction.value.len())),
            row_value(format!("caret: {}", props.interaction.cursor)),
            row_value(format!("rows: {}", props.text_area.measured_rows)),
        ];
    }
    [
        row_value(format!("state: {}", props.state_id.as_str())),
        row_value(format!("open: {}", props.interaction.open)),
        row_value(format!("selected: {}", props.interaction.has_selection)),
        row_value(format!("screen: {}", scenario.screen_state.state_label)),
    ]
}

pub(super) fn history_rows(example: &StoryExample, scenario: ScenarioContext<'_>) -> Vec<String> {
    if scenario.screen_state.last_action != "none" {
        return vec![
            row_value(format!("action: {}", scenario.screen_state.last_action)),
            row_value(format!("event: {}", scenario.screen_state.last_event)),
            row_value(format!("set: {}", scenario.screen_state.last_setting)),
        ];
    }
    vec![
        "action: none".to_string(),
        "event: waiting for operation".to_string(),
        row_value(format!("target: {}", example.page)),
    ]
}

pub(super) fn quality_rows(scenario: ScenarioContext<'_>) -> [String; INSPECTOR_ROW_GROUP_COUNT] {
    let screen_control = if scenario.screen_state.last_action == "none" {
        "screen controls: ready"
    } else {
        "screen controls: active"
    };
    [
        "preview: rendered".to_string(),
        "settings: visible".to_string(),
        screen_control.to_string(),
        "numeric gate: required".to_string(),
    ]
}

pub(super) fn rows_fit(examples: &[StoryExample]) -> bool {
    inspector_rows_fit::rows_fit(examples)
}

pub(super) fn is_button_page(page: &str) -> bool {
    matches!(
        page,
        "button" | "text-button" | "svg-button" | "icon-text-button"
    )
}

fn is_virtualized_page(page: &str) -> bool {
    matches!(
        page,
        "list" | "selection-list" | "command-palette" | "diagnostics-list"
    )
}

fn is_binary_choice_page(page: &str) -> bool {
    matches!(page, "checkbox" | "radio" | "toggle" | "segmented-toggle")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StoryCatalog;
    use crate::test_assert::KucTestExpect;
    use crate::visual::panel_screen_state::PanelOptionControl;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn inspector_rows_cover_panel_hidden_scrollbar_and_active_button_state() {
        let examples = StoryCatalog.examples();
        let panel = examples
            .iter()
            .find(|example| example.page == "panel")
            .kuc_expect("panel story must exist");
        let mut panel_state = StorybookScreenState::default();
        panel_state
            .panel
            .apply_option(PanelOptionControl::ScrollbarVisible(false));
        let panel_rows = settings_rows(
            panel.tree.root(),
            panel,
            ScenarioContext::for_test("panel", 0, &panel_state),
        );
        assert!(panel_rows.iter().any(|row| row.contains("off")));
        assert_eq!("Panel settings", settings_title(panel));

        let button = examples
            .iter()
            .find(|example| example.page == "button")
            .kuc_expect("button story must exist");
        let button_state = StorybookScreenState {
            action_count: 1,
            settings_revision: 1,
            ..StorybookScreenState::default()
        };
        let spec = StorybookInteractionSpec::for_page("button");
        let button_rows = settings_rows(
            button.tree.root(),
            button,
            ScenarioContext::for_test("button", 0, &button_state),
        );
        assert!(button_rows.iter().any(|row| row.contains(spec.after)));
        assert!(button_rows.iter().any(|row| row.contains(spec.event)));
    }
}
