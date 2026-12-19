use super::{
    Canvas, Path, StorybookVisual, button_options, navigation_tree, panel_scroll_state,
    preset_tab_scroll, render, screen_state, window_interaction,
};

impl StorybookVisual {
    pub fn save_preset_png(
        self,
        path: &Path,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
    ) -> image::ImageResult<()> {
        self.render_preset(theme_id, selected_page, preset_index, 0)
            .save_png(path)
    }

    pub fn save_clicked_preset_scrolled_png_with_scrollbar(
        self,
        path: &Path,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
        scrollbar_visible: bool,
    ) -> image::ImageResult<()> {
        self.render_clicked_preset_with_scrollbar(
            theme_id,
            selected_page,
            preset_index,
            scroll_y,
            scrollbar_visible,
        )
        .save_png(path)
    }

    #[must_use]
    pub fn render_clicked_preset_with_scrollbar(
        self,
        theme_id: &str,
        selected_page: &str,
        preset_index: usize,
        scroll_y: usize,
        scrollbar_visible: bool,
    ) -> Canvas {
        let screen_state = clicked_preset_screen_state(selected_page, preset_index);
        render::render_storybook_canvas_with_options(render::StorybookRenderOptions {
            theme_id,
            selected_page,
            selected_instance_id: window_interaction::DEFAULT_INSTANCE_ID,
            preset_index,
            preset_tab_scroll_x: preset_tab_scroll::active_index_scroll_x(
                selected_page,
                preset_index,
            ),
            scroll_y,
            scrollbar_visible,
            panel_scroll: panel_scroll_state::PanelScrollOffsets::default(),
            tree_expansion: navigation_tree::TreeExpansionState::default(),
            show_navigation_lines: true,
            show_navigation_text_connectors: false,
            screen_state,
        })
    }
}

pub(super) fn clicked_preset_screen_state(
    selected_page: &str,
    preset_index: usize,
) -> screen_state::StorybookScreenState {
    let mut screen_state = screen_state::StorybookScreenState::default();
    if selected_page == "checkbox" && preset_index == 2 {
        return screen_state;
    }
    if selected_page == "checkbox" && preset_index == 1 {
        screen_state.apply_checkbox_checked_preset_default();
    }
    if button_options::is_button_page(selected_page) {
        screen_state.register_button_click(selected_page);
    } else {
        screen_state.register_preview_action(selected_page);
    }
    screen_state
}
