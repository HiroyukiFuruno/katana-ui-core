use super::*;

#[test]
fn tooltip_setting_option_updates_overlay_state() {
    assert_settings_page_changes_body(PAGE);
}

#[test]
fn tooltip_preview_action_opens_hover_state() {
    assert_clicked_page_changes_body(PAGE);
}

#[test]
fn tooltip_non_anchor_hover_and_focus_do_not_open_tooltip() {
    let component = preview_detail::component_action_hit_rect(PAGE);
    let mut hover_state = page_state();

    assert!(!apply_hover_at(
        &mut hover_state,
        component.x + 1,
        component.y + 1
    ));
    assert_eq!("none", hover_state.screen_state.last_action);
    assert_eq!("none", hover_state.screen_state.last_event);
    assert_eq!("idle", hover_state.screen_state.state_label);

    let mut focus_state = page_state();
    assert!(!focus_clickable_at_for_audit(
        &mut focus_state,
        component.x + 1,
        component.y + 1
    ));
    assert_eq!("none", focus_state.screen_state.last_action);
    assert_eq!("none", focus_state.screen_state.last_event);
    assert_eq!("idle", focus_state.screen_state.state_label);
}

#[test]
fn tooltip_idle_does_not_render_open_bubble_until_hover_or_focus() {
    let colors = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let idle = StorybookVisual.render_preset(DARK_THEME, PAGE, ANCHOR_PRESET, 0);
    let hover = StorybookVisual.render_preset(DARK_THEME, PAGE, HOVER_PRESET, 0);
    let component = preview_detail::component_action_hit_rect(PAGE);
    let border_x = component.x + BUBBLE_X;
    let border_y = component.y + BUBBLE_Y;
    let sample_x = component.x + BUBBLE_X + BUBBLE_WIDTH - BUBBLE_SAMPLE_OFFSET;
    let sample_y = component.y + BUBBLE_Y + BUBBLE_SAMPLE_OFFSET;

    assert_ne!(
        Some(colors.border),
        pixel_at(&idle, border_x, border_y),
        "idle tooltip must not draw the closed bubble border"
    );
    assert_eq!(
        Some(colors.accent),
        pixel_at(&hover, sample_x, sample_y),
        "hover preset must reveal the bubble through the core hover-open state"
    );
}

#[test]
fn tooltip_story_connects_core_hover_callback_log() {
    let examples = StoryCatalog.examples();
    let story = examples
        .iter()
        .find(|example| example.page == PAGE)
        .kuc_expect("tooltip story exists");

    assert!(story.callback_logs.iter().any(|callback| {
        callback.action == "hover_start" && callback.after.contains("open=true")
    }));
}

#[test]
fn tooltip_light_and_dark_anchor_uses_theme_surface() {
    assert_anchor_token(DARK_THEME, ThemeSnapshot::dark());
    assert_anchor_token(LIGHT_THEME, ThemeSnapshot::light());
}

pub(super) fn render_state(state: &StorybookWindowState) -> super::super::Canvas {
    render::render_storybook_canvas_with_screen_state(
        DARK_THEME,
        PAGE,
        state.preset_index,
        state.screen_state.clone(),
    )
}

pub(super) fn assert_anchor_token(theme_id: &str, theme: ThemeSnapshot) {
    let canvas = StorybookVisual.render_preset(theme_id, PAGE, ANCHOR_PRESET, 0);
    let colors = palette::VisualPalette::from_theme(&theme);
    let component = preview_detail::component_action_hit_rect(PAGE);

    assert_eq!(
        Some(colors.surface),
        pixel_at(
            &canvas,
            component.x + ANCHOR_X + BUBBLE_SAMPLE_OFFSET,
            component.y + ANCHOR_Y + BUBBLE_SAMPLE_OFFSET
        )
    );
}
