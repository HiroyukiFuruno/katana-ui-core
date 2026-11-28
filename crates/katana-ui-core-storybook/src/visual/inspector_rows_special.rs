use super::{
    ScenarioContext, StoryExample, StorybookInteractionSpec, UiNode, is_button_page,
    is_virtualized_page, row_value, with_option_rows,
};

pub(super) fn tree(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if example.page == "tree-view" {
        return Some(with_option_rows(
            example.page,
            vec![
                "line: solid 1px enabled".to_string(),
                "node markers: branch/leaf visible".to_string(),
                "font/theme: body / dark".to_string(),
                "context menu: enabled".to_string(),
                "default open: true".to_string(),
                "trigger: icon+text chevron".to_string(),
                "virtual: on range + total".to_string(),
                "rows: overscan/provider".to_string(),
            ],
        ));
    }
    None
}

pub(super) fn panel(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if example.page == "panel" {
        let panel = scenario.screen_state.panel;
        let active = panel.child(panel.active_panel);
        return Some(with_option_rows(
            example.page,
            vec![
                row_value(format!("panel.active: {}", panel.active_panel.label())),
                row_value(format!("panel.vertical_scroll: y={}", active.scroll_y)),
                row_value(format!("panel.horizontal_scroll: x={}", active.scroll_x)),
                row_value(format!(
                    "panel.scrollbar_visibility: {}",
                    if active.scrollbar_visible {
                        "on"
                    } else {
                        "off"
                    }
                )),
            ],
        ));
    }
    None
}

pub(super) fn virtualized(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if is_virtualized_page(example.page) {
        return Some(with_option_rows(
            example.page,
            vec![
                "virtual: on -> off".to_string(),
                "overscan: 2 -> 4".to_string(),
                "row height: fixed -> variable".to_string(),
                "range/total: logged".to_string(),
            ],
        ));
    }
    if example.page == "context-menu" {
        let props = &node.props().context_menu;
        return Some(with_option_rows(
            example.page,
            vec![
                row_value(format!("anchor: {:?}", props.anchor)),
                row_value(format!("placement: {:?}", props.placement_used)),
                "items: section/action/submenu".to_string(),
                "log: opened/highlight/select".to_string(),
            ],
        ));
    }
    None
}

pub(super) fn overlay(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if example.page == "popover" {
        return Some(with_option_rows(
            example.page,
            vec![
                "placement: bottom-start".to_string(),
                "arrow: surface-raised".to_string(),
                "focus: first interactive".to_string(),
                "slot: heading/body/action".to_string(),
            ],
        ));
    }
    if example.page == "hover-card" {
        return Some(with_option_rows(
            example.page,
            vec![
                "delay: open100 close50".to_string(),
                "placement: pointer follow".to_string(),
                "focus: keep open".to_string(),
                "slot: heading/body/action".to_string(),
            ],
        ));
    }
    None
}

pub(super) fn feedback(
    node: &UiNode,
    example: &StoryExample,
    scenario: ScenarioContext<'_>,
) -> Option<Vec<String>> {
    let _ = (node, scenario);
    if example.page == "toolbar" {
        return Some(with_option_rows(
            example.page,
            vec![
                "actions: add/remove".to_string(),
                "priority: visible/hidden".to_string(),
                "overflow: Menu".to_string(),
                "mode/density: icon/default".to_string(),
            ],
        ));
    }
    if example.page == "badge" {
        return Some(with_option_rows(
            example.page,
            vec![
                "role: passive status".to_string(),
                "actions: none".to_string(),
                "dismiss: use Chip".to_string(),
                "tone: status token".to_string(),
            ],
        ));
    }
    None
}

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
