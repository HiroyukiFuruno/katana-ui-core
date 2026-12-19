use super::*;

#[test]
fn breadcrumb_story_materializes_current_item_and_overflow_menu_props() -> Result<(), &'static str>
{
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|it| it.page == PAGE)
        .ok_or("breadcrumb story missing")?;
    let root = story.tree.root();

    assert_eq!("Breadcrumb", root.props().label);
    assert!(root.props().interaction.open);
    assert_eq!(3, root.props().interaction.item_count);
    assert_eq!(0, root.props().interaction.selected_index);
    assert_eq!("root", root.props().interaction.value);
    assert!(
        story
            .callback_logs
            .iter()
            .any(|it| it.action == "breadcrumb_click" && it.after.contains("event=route_changed"))
    );
    Ok(())
}

pub(super) fn assert_breadcrumb_hover_updates_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let target = breadcrumb_file_target();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(apply_hover_at(&mut state, target.x + 1, target.y + 1));

    assert_eq!("breadcrumb_hover", state.screen_state.last_action);
    assert_eq!("breadcrumb_hovered", state.screen_state.last_event);
    assert_eq!("interaction.hovered", state.screen_state.last_setting);
    assert_eq!("route=2", state.screen_state.state_label);
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

pub(super) fn assert_breadcrumb_focus_updates_state() {
    let mut state = StorybookWindowState {
        selected_page: PAGE,
        ..StorybookWindowState::default()
    };
    let target = breadcrumb_file_target();
    let before = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );

    assert!(focus_clickable_at_for_audit(
        &mut state,
        target.x + 1,
        target.y + 1
    ));

    assert_eq!("breadcrumb_focus", state.screen_state.last_action);
    assert_eq!("breadcrumb_focused", state.screen_state.last_event);
    assert_eq!("interaction.focused", state.screen_state.last_setting);
    assert_eq!("route=2", state.screen_state.state_label);
    assert!(state.screen_state.is_button_focused());
    let after = render::render_storybook_canvas_with_screen_state(
        state.theme_id,
        state.selected_page,
        state.preset_index,
        state.screen_state.clone(),
    );
    assert!(component_body_pixel_diff(PAGE, &before, &after) > BODY_DIFF_THRESHOLD);
}

pub(super) fn assert_bar_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, TRAIL_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + BAR_X + BAR_SAMPLE_X_OFFSET,
            component.y + BAR_Y + BAR_SAMPLE_Y_OFFSET
        )
    );
}
