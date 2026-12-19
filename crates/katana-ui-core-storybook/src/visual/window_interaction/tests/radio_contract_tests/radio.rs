use super::*;

#[test]
fn radio_visual_and_catalog_use_same_typed_action_names() -> Result<(), String> {
    let radio = StoryCatalog
        .examples()
        .into_iter()
        .find(|it| it.page == "radio")
        .ok_or_else(|| "radio story missing".to_string())?;
    let catalog_actions: BTreeSet<String> = radio
        .callback_logs
        .iter()
        .map(|it| it.action.clone())
        .filter(|it| {
            matches!(
                it.as_str(),
                "radio_state_read" | "radio_select" | "radio_reset"
            )
        })
        .collect();

    let mut state = StorybookWindowState {
        selected_page: "radio",
        ..StorybookWindowState::default()
    };
    let read = dedicated_dod_form_binary_choice_live::radio_state_read_button_rect(HERO_X, HERO_Y);
    let select = dedicated_dod_form_binary_choice_live::radio_select_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::radio_reset_button_rect(HERO_X, HERO_Y);
    let mut visual_actions: BTreeSet<String> = BTreeSet::new();
    for point in [
        (read.x + CLICK_CENTER, read.y + CLICK_CENTER),
        (select.x + CLICK_CENTER, select.y + CLICK_CENTER),
        (reset.x + CLICK_CENTER, reset.y + CLICK_CENTER),
    ] {
        assert!(apply_click(&mut state, point.0, point.1));
        visual_actions.insert(state.screen_state.last_action.to_string());
    }

    assert_eq!(catalog_actions, visual_actions);
    Ok(())
}

#[test]
fn radio_disabled_option_blocks_select_and_reset_mutation() {
    let mut state = StorybookWindowState {
        selected_page: "radio",
        ..StorybookWindowState::default()
    };
    let disabled_option = storybook_ui_option_contract::options_for_page("radio")
        .iter()
        .find(|option| option.setting == "disabled")
        .cloned()
        .kuc_expect("radio disabled option must exist");
    assert!(
        state
            .screen_state
            .register_binary_choice_contract_setting("radio", disabled_option)
    );
    assert!(state.screen_state.is_radio_disabled());
    let before_state = state.screen_state.clone();
    let before_canvas = render_radio(&state);
    let select = dedicated_dod_form_binary_choice_live::radio_select_button_rect(HERO_X, HERO_Y);
    let reset = dedicated_dod_form_binary_choice_live::radio_reset_button_rect(HERO_X, HERO_Y);

    assert!(apply_click(
        &mut state,
        select.x + CLICK_CENTER,
        select.y + CLICK_CENTER
    ));
    assert!(apply_click(
        &mut state,
        reset.x + CLICK_CENTER,
        reset.y + CLICK_CENTER
    ));
    let after_canvas = render_radio(&state);

    assert_eq!(before_state, state.screen_state);
    assert_eq!(
        0,
        component_body_pixel_diff("radio", &before_canvas, &after_canvas)
    );
}

#[test]
fn radio_group_selection_keeps_only_one_selected_index() {
    let mut state = StorybookWindowState {
        selected_page: "radio",
        ..StorybookWindowState::default()
    };
    let first = dedicated_dod_form_binary_choice_live::radio_row_rect(0, HERO_X, HERO_Y);
    let second = dedicated_dod_form_binary_choice_live::radio_row_rect(1, HERO_X, HERO_Y);

    assert!(apply_click(
        &mut state,
        first.x + CLICK_CENTER,
        first.y + CLICK_CENTER
    ));
    assert!(state.screen_state.radio_state_snapshot().checked);
    assert!(
        state
            .screen_state
            .radio_state_snapshot()
            .interaction
            .has_selection
    );
    assert_eq!(
        0,
        state
            .screen_state
            .radio_state_snapshot()
            .interaction
            .selected_index
    );
    let first_canvas = render_radio(&state);

    assert_eq!(
        Some(StorybookButtonOperation::RadioSelectIndex(1)),
        button_operation_at(&state, second.x + CLICK_CENTER, second.y + CLICK_CENTER)
    );
    assert!(apply_click(
        &mut state,
        second.x + CLICK_CENTER,
        second.y + CLICK_CENTER
    ));
    assert!(state.screen_state.radio_state_snapshot().checked);
    assert!(
        state
            .screen_state
            .radio_state_snapshot()
            .interaction
            .has_selection
    );
    assert_eq!(
        1,
        state
            .screen_state
            .radio_state_snapshot()
            .interaction
            .selected_index
    );
    let second_canvas = render_radio(&state);

    assert!(component_body_pixel_diff("radio", &first_canvas, &second_canvas) > 0);
}

pub(super) fn render_radio(state: &StorybookWindowState) -> super::super::super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        "radio",
        state.preset_index,
        state.screen_state.clone(),
    )
}
