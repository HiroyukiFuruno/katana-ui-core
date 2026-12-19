use super::*;

#[test]
fn storybook_root_scrollbar_is_hidden_by_default() {
    let canvas = render::render_storybook_canvas_for_preset(DARK_THEME, PANEL_PAGE, 0, 0);
    let accent = palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).accent;

    assert_ne!(
        Some(accent),
        pixel_at_rect(&canvas, scrollbar::thumb_rect(0)),
        "Storybook 全体の右端スクロールバーは既定で表示しない"
    );
}

#[test]
fn panel_inspector_setting_hides_panel_component_scrollbars() {
    let visible = render_panel(None);
    let mut state = screen_state::StorybookScreenState::default();
    apply_scrollbar_hidden_setting(&mut state);
    let hidden = render_panel(Some(state));
    let accent = palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).accent;

    assert!(color_count(&visible, preview_vertical_track(), accent) > 0);
    assert_eq!(
        0,
        color_count(&hidden, preview_vertical_track(), accent),
        "Panel の右メニュー設定は部品内スクロールバーを直接切り替える"
    );
}

#[test]
fn panel_preview_action_moves_inner_panel_scrollbar() {
    let before = render_panel(None);
    let mut state = screen_state::StorybookScreenState::default();
    state.register_preview_action(PANEL_PAGE);
    let after = render_panel(Some(state));
    let accent = palette::VisualPalette::from_theme(&ThemeSnapshot::dark()).accent;

    let before_y = first_color_y(&before, preview_vertical_track(), accent);
    let after_y = first_color_y(&after, preview_vertical_track(), accent);

    assert!(
        after_y > before_y,
        "Panel In Panel のスクロールバーは操作後の scroll_y を反映する"
    );
}

#[test]
fn panel_story_presets_have_substantial_visual_differences() {
    let active = render_panel_preset(0);
    let vertical = render_panel_preset(VERTICAL_PRESET);
    let horizontal = render_panel_preset(HORIZONTAL_PRESET);
    let toggle = render_panel_preset(SCROLLBAR_PRESET);
    let nested = render_panel_preset(NESTED_PRESET);
    let rect = preview_detail::component_action_hit_rect(PANEL_PAGE);

    for (label, diff) in [
        (
            "active/vertical",
            region_pixel_diff(&active, &vertical, rect),
        ),
        (
            "vertical/horizontal",
            region_pixel_diff(&vertical, &horizontal, rect),
        ),
        (
            "horizontal/toggle",
            region_pixel_diff(&horizontal, &toggle, rect),
        ),
        ("toggle/nested", region_pixel_diff(&toggle, &nested, rect)),
    ] {
        assert!(
            diff > PANEL_DIFF_THRESHOLD,
            "{label} preset diff was {diff}; Panel tabs must not be decorative"
        );
    }
}

pub(super) fn render_panel(state: Option<screen_state::StorybookScreenState>) -> Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: DARK_THEME,
        selected_page: PANEL_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: NESTED_PRESET,
        preset_tab_scroll_x: 0,
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        tree_expansion: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: state.unwrap_or_default(),
    })
}

pub(super) fn apply_scrollbar_hidden_setting(state: &mut screen_state::StorybookScreenState) {
    state.register_settings_contract_change(
        PANEL_PAGE,
        storybook_ui_option_contract::StorybookUiOptionContract::new(
            "scrollbar_visibility",
            "on",
            "off",
        ),
    );
}

pub(super) fn render_panel_preset(preset_index: usize) -> Canvas {
    render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
        theme_id: DARK_THEME,
        selected_page: PANEL_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index,
        preset_tab_scroll_x: 0,
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        tree_expansion: Default::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: Default::default(),
    })
}

pub(super) fn preview_vertical_track() -> layout_metrics::LayoutRect {
    layout_metrics::LayoutRect::new(
        preview_detail::HERO_PREVIEW_X_FOR_TEST + PREVIEW_SLOT_X + PREVIEW_SLOT_WIDTH
            - CHILD_SCROLLBAR_RIGHT_INSET,
        preview_detail::HERO_PREVIEW_Y_FOR_TEST + PREVIEW_SLOT_Y + CHILD_SCROLLBAR_TOP_INSET,
        CHILD_SCROLLBAR_TRACK_WIDTH,
        PREVIEW_SLOT_HEIGHT - CHILD_SCROLLBAR_VERTICAL_INSET,
    )
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}

pub(super) fn pixel_at_rect(canvas: &Canvas, rect: layout_metrics::LayoutRect) -> Option<u32> {
    pixel_at(canvas, rect.x + rect.width / 2, rect.y + rect.height / 2)
}

pub(super) fn color_count(canvas: &Canvas, rect: layout_metrics::LayoutRect, color: u32) -> usize {
    let mut count = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            if pixel_at(canvas, current_x, current_y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}
