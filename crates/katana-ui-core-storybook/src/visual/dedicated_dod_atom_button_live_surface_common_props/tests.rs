use super::{
    Canvas, Rect, ScenarioContext, StorybookButtonTabIndex, StorybookButtonZIndex, VisualPalette,
    draw_tab_index_marker, draw_z_index_marker, draw_z_index_shadow,
};
use crate::visual::screen_state::StorybookScreenState;
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn disabled_tab_index_and_overlay_z_index_draw_their_distinct_markers() {
    let palette = VisualPalette::from_theme(&ThemeSnapshot::dark());
    let mut canvas = Canvas::new(80, 80, palette.surface);
    let rect = Rect::new(16, 16, 40, 40);
    let mut state = StorybookScreenState::default();
    state.button_options.tab_index = StorybookButtonTabIndex::Disabled;
    state.button_options.z_index = StorybookButtonZIndex::Overlay;
    let scenario = ScenarioContext {
        selected_page: "button",
        selected_instance_id: "button.preview",
        preset_index: 0,
        preset_tab_scroll_x: 0,
        tree_expansion: Default::default(),
        scrollbar_visible: true,
        panel_scroll: Default::default(),
        screen_state: &state,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
    };

    draw_tab_index_marker(&mut canvas, &palette, scenario, rect);
    draw_z_index_marker(&mut canvas, &palette, scenario, rect);
    draw_z_index_shadow(&mut canvas, &palette, rect, StorybookButtonZIndex::Overlay);

    assert!(canvas.non_background_pixels(palette.surface) > 0);
}
