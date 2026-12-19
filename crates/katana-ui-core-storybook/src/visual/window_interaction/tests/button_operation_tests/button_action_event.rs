use super::*;

#[test]
fn each_button_variant_hit_rect_emits_its_own_action_and_event() {
    for &(page, action, event) in BUTTON_VARIANT_PAGES {
        let mut state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };
        let target = preview_detail::button_action_hit_rect(page);

        assert!(target.width > 0, "{page} hit rect missing");
        assert_eq!(
            Some(StorybookButtonOperation::PreviewButton),
            button_operation_at(
                &state,
                target.x + target.width / 2,
                target.y + target.height / 2
            ),
            "{page} hit rect must map to the visible button body"
        );
        assert!(apply_click(
            &mut state,
            target.x + target.width / 2,
            target.y + target.height / 2
        ));
        assert_eq!(action, state.screen_state.last_action, "{page} action");
        assert_eq!(event, state.screen_state.last_event, "{page} event");
        assert_eq!(1, state.screen_state.action_count, "{page} action count");
    }
}

#[test]
fn button_variant_hover_uses_pointer_cursor() {
    for page in BUTTON_FAMILY_CURSOR_PAGES {
        let state = StorybookWindowState {
            selected_page: page,
            ..StorybookWindowState::default()
        };
        let target = preview_detail::component_action_hit_rect(page);

        assert_eq!(
            StorybookCursorStyle::PointingHand,
            cursor_style_at_for_test(
                &state,
                target.x + target.width / 2,
                target.y + target.height / 2
            ),
            "{page} hover cursor"
        );
    }
}

pub(super) fn assert_button_option_control_updates_action_event_state_option_and_rendering(
    control: StorybookButtonOptionControl,
) {
    let mut state = button_state();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    let rect = control_rect(control);

    assert_eq!(
        Some(StorybookButtonOperation::ButtonOption(control)),
        button_operation_at(&state, rect.x + 1, rect.y + 1)
    );
    assert!(apply_click(&mut state, rect.x + 1, rect.y + 1));
    assert_eq!(1, state.screen_state.settings_revision);
    assert_eq!("button_option_apply", state.screen_state.last_action);
    assert_eq!("button_option_changed", state.screen_state.last_event);
    assert_eq!(control.setting_name(), state.screen_state.last_setting);
    assert_eq!(
        control.setting_value(state.screen_state.button_options),
        state.screen_state.last_setting_value
    );
    assert_eq!(
        control.state_label(state.screen_state.button_options),
        state.screen_state.state_label
    );

    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(pixel_diff(&before, &after) > UI_INTERACTION_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(&before, &after) > BUTTON_BODY_DIFF_THRESHOLD);
}

pub(super) fn component_body_pixel_diff(
    before: &crate::visual::Canvas,
    after: &crate::visual::Canvas,
) -> usize {
    let rect = preview_detail::button_action_hit_rect("button");
    let mut diff = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}

pub(super) fn click_page(state: &mut StorybookWindowState, page: &'static str) {
    let target = click_target_for_page(page);

    assert!(target.is_some());
    if let Some((x, y)) = target {
        assert!(apply_click(state, x, y));
    }
}

pub(super) fn click_target_for_page(page: &str) -> Option<(usize, usize)> {
    for y in 0..layout_metrics::CONTENT_HEIGHT {
        let x = layout_metrics::NAV_ROW_X + 1;
        if matches!(
            row_from_click(x, y, Default::default()),
            Some(
                NavigationRow::Page { page: found, .. }
                | NavigationRow::PageWithoutSection { page: found, .. }
            ) if found == page
        ) {
            return Some((x, y));
        }
    }
    None
}
