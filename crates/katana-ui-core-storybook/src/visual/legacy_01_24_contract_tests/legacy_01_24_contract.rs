use super::*;

#[test]
fn legacy_01_24_contract_cases_cover_every_legacy_number() {
    let numbers: BTreeSet<u8> = legacy_01_24_contracts().map(|case| case.number).collect();

    for number in FIRST_LEGACY_NUMBER..=LAST_LEGACY_NUMBER {
        assert!(numbers.contains(&number), "legacy {number:02} is missing");
    }
}

#[test]
fn legacy_01_24_specs_and_presets_are_explicit_per_widget() {
    for case in legacy_01_24_contracts() {
        let spec = StorybookInteractionSpec::for_page(case.page);
        let presets = StoryPresetLabels::for_page(case.page);

        assert_eq!(case.action, spec.action, "{} action", case.label);
        assert_eq!(case.event, spec.event, "{} event", case.label);
        assert_eq!(case.option, spec.option, "{} option", case.label);
        assert_eq!(case.after, spec.after, "{} after", case.label);
        assert_eq!(case.state, spec.state, "{} state", case.label);
        assert!(
            presets.contains(&case.preset),
            "{} preset `{}` missing in {presets:?}",
            case.label,
            case.preset
        );
    }
}

#[test]
fn legacy_01_24_catalog_model_contains_expected_core_node_kind() {
    let examples = StoryCatalog.examples();
    for case in legacy_01_24_contracts() {
        let example = examples.iter().find(|it| it.page == case.page);

        assert!(example.is_some(), "{} page missing", case.label);
        let Some(example) = example else {
            continue;
        };
        assert!(
            contains_kind(example.tree.root(), expected_kind(case.page)),
            "{} model lacks expected core node kind",
            case.label
        );
        assert!(
            example.contract.is_complete(),
            "{} story contract incomplete",
            case.label
        );
    }
}

#[test]
fn legacy_01_24_clicks_emit_expected_action_event_state_and_repaint_body() {
    for case in legacy_01_24_contracts() {
        let mut state = new_state(case.page);
        let before = render_state(&state);

        assert!(click_preview(&mut state, case.page), "{} click", case.label);
        assert_eq!(1, state.screen_state.action_count, "{} count", case.label);
        assert_eq!(
            case.action, state.screen_state.last_action,
            "{} action",
            case.label
        );
        assert_eq!(
            case.event, state.screen_state.last_event,
            "{} event",
            case.label
        );
        assert_eq!(
            case.state, state.screen_state.state_label,
            "{} state",
            case.label
        );
        assert_body_repainted(case, &before, &render_state(&state), "click");
    }
}

pub(super) fn contains_kind(node: &UiNode, kind: UiNodeKind) -> bool {
    node.kind() == kind
        || node
            .children()
            .iter()
            .any(|child| contains_kind(child, kind))
}

#[test]
fn legacy_01_24_settings_mutate_option_and_repaint_body() {
    for case in legacy_01_24_contracts() {
        let mut state = new_state(case.page);
        let before = render_state(&state);

        assert!(
            click_settings(&mut state, case.page),
            "{} settings",
            case.label
        );
        assert_eq!(
            1, state.screen_state.settings_revision,
            "{} revision",
            case.label
        );
        assert_setting(case, &state);
        assert_body_repainted(case, &before, &render_state(&state), "settings");
    }
}

pub(super) fn new_state(page: &'static str) -> StorybookWindowState {
    StorybookWindowState {
        selected_page: page,
        ..StorybookWindowState::default()
    }
}

pub(super) fn render_state(state: &StorybookWindowState) -> Canvas {
    render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn click_preview(state: &mut StorybookWindowState, page: &str) -> bool {
    click_rect(state, preview_detail::component_action_hit_rect(page))
}

pub(super) fn click_settings(state: &mut StorybookWindowState, page: &str) -> bool {
    click_rect(state, setting_rect(page))
}

pub(super) fn setting_rect(page: &str) -> layout_metrics::LayoutRect {
    if is_button_page(page) {
        return control_rect(StorybookButtonOptionControl::Border);
    }
    layout_metrics::button_setting_hit_rect()
}

pub(super) fn click_rect(
    state: &mut StorybookWindowState,
    rect: layout_metrics::LayoutRect,
) -> bool {
    assert!(rect.width > 0, "empty click rect");
    apply_click(
        state,
        rect.x + CLICK_POINT_OFFSET,
        rect.y + CLICK_POINT_OFFSET,
    )
}

pub(super) fn assert_body_repainted(
    case: &LegacyPageContract,
    before: &Canvas,
    after: &Canvas,
    phase: &str,
) {
    assert!(
        component_body_pixel_diff(case.page, before, after) > BODY_REPAINT_THRESHOLD,
        "{} {phase} did not repaint component body",
        case.label
    );
}
