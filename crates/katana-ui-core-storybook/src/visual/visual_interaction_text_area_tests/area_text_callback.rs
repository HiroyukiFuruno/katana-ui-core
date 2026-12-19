use super::*;

#[test]
fn text_area_trailing_icon_button_emits_callback_action() {
    let mut state = window_interaction::StorybookWindowState {
        selected_page: PAGE,
        preset_index: TRAILING_BUTTONS_PRESET,
        ..window_interaction::StorybookWindowState::default()
    };
    let origin = preview_detail::component_action_hit_rect(PAGE);
    let rect = super::super::dedicated_dod_form_input_live::text_area_trailing_icon_button_rects(
        origin.x, origin.y,
    )[0];

    assert!(window_interaction::apply_click(
        &mut state,
        rect.x + 1,
        rect.y + 1
    ));
    assert_eq!("text_area_icon_button", state.screen_state.last_action);
    assert_eq!(
        "text_area_icon_button_clicked",
        state.screen_state.last_event
    );
    assert_eq!(
        "text_area.trailing_icon_buttons.action",
        state.screen_state.last_setting
    );
    assert_eq!("icon_button=clicked", state.screen_state.state_label);
}

#[test]
fn text_area_storybook_uses_external_search_svg_source_and_callback() -> Result<(), String> {
    let examples = crate::StoryCatalog.examples();
    let text_area = examples
        .iter()
        .find(|it| it.page == PAGE)
        .ok_or_else(|| "text-area story example".to_string())?;
    let text_entry = &text_area.tree.root().props().text_entry;

    assert_eq!(
        Some(crate::storybook_svg_fixtures::SEARCH_SVG),
        text_entry
            .leading_slot
            .as_ref()
            .and_then(|slot| slot.icon.as_ref())
            .map(|icon| icon.svg_source.as_str())
    );
    assert_eq!(
        Some("text_area.clear"),
        text_entry
            .trailing_icon_buttons
            .first()
            .and_then(|slot| slot.action.as_ref())
            .map(|action| action.callback.as_str())
    );
    Ok(())
}

#[test]
fn text_area_light_and_dark_surfaces_use_theme_tokens() {
    assert_text_area_tokens(DARK_THEME, ThemeSnapshot::dark());
    assert_text_area_tokens(LIGHT_THEME, ThemeSnapshot::light());
}

pub(super) fn assert_text_area_tokens(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, CHAT_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let area_x = rect.x + TEXT_AREA_X_OFFSET;
    let area_y = rect.y + TEXT_AREA_Y_OFFSET;

    assert_eq!(Some(colors.border), pixel_at(&canvas, area_x, area_y));
    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            area_x + TEXT_AREA_FILL_SAMPLE_X_OFFSET,
            area_y + TEXT_AREA_FILL_SAMPLE_Y_OFFSET
        )
    );
}

#[test]
fn text_area_resize_and_scroll_presets_render_only_when_enabled() {
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let chat = StorybookVisual.render_preset(DARK_THEME, PAGE, CHAT_PRESET, 0);
    let resize = StorybookVisual.render_preset(DARK_THEME, PAGE, RESIZE_PRESET, 0);
    let vertical = StorybookVisual.render_preset(DARK_THEME, PAGE, VERTICAL_SCROLL_PRESET, 0);
    let horizontal = StorybookVisual.render_preset(DARK_THEME, PAGE, HORIZONTAL_SCROLL_PRESET, 0);
    let rect = preview_detail::component_action_hit_rect(PAGE);
    let grip_x = rect.x + TEXT_AREA_RESIZE_GRIP_X_OFFSET;
    let grip_y = rect.y + TEXT_AREA_RESIZE_GRIP_Y_OFFSET;

    assert_ne!(Some(colors.accent), pixel_at(&chat, grip_x, grip_y));
    assert_eq!(Some(colors.accent), pixel_at(&resize, grip_x, grip_y));
    assert!(component_body_pixel_diff(PAGE, &chat, &vertical) > BODY_DIFF_THRESHOLD);
    assert!(component_body_pixel_diff(PAGE, &chat, &horizontal) > BODY_DIFF_THRESHOLD);
}
