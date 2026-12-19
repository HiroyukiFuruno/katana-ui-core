use super::{
    Canvas, ContentFrameCache, ContentFrameKey, DEFAULT_STORYBOOK_PAGE, FRAME_RENDERER,
    PanelScrollOffsets, StoryCatalog, StorybookFrameRenderer, StorybookRenderOptions,
    StorybookScreenState, ThemeFrameCache, ThemeSnapshot, TreeExpansionState, VIEWPORT_HEIGHT,
    apply_preset_default_screen_state, preset_tab_scroll,
};
#[cfg(test)]
use crate::visual::render_cache::StorybookFrameRendererStats;

pub(in super::super) fn render_storybook_canvas() -> Canvas {
    render_storybook_canvas_for("dark", DEFAULT_STORYBOOK_PAGE, false)
}

pub(in super::super) fn render_storybook_canvas_for(
    theme_id: &str,
    selected_page: &str,
    operation: bool,
) -> Canvas {
    render_storybook_canvas_for_preset(theme_id, selected_page, usize::from(operation), 0)
}

pub(in super::super) fn render_storybook_canvas_scrolled(
    theme_id: &str,
    selected_page: &str,
    operation: bool,
    scroll_y: usize,
) -> Canvas {
    render_storybook_canvas_for_preset(theme_id, selected_page, usize::from(operation), scroll_y)
}

pub(in super::super) fn render_storybook_canvas_for_preset(
    theme_id: &str,
    selected_page: &str,
    preset_index: usize,
    scroll_y: usize,
) -> Canvas {
    render_storybook_canvas_with_options(StorybookRenderOptions {
        theme_id,
        selected_page,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index,
        preset_tab_scroll_x: preset_tab_scroll::active_index_scroll_x(selected_page, preset_index),
        scroll_y,
        scrollbar_visible: true,
        panel_scroll: PanelScrollOffsets::default(),
        tree_expansion: TreeExpansionState::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: StorybookScreenState::default(),
    })
}

pub(in super::super) fn render_storybook_canvas_with_options(
    mut options: StorybookRenderOptions<'_>,
) -> Canvas {
    apply_preset_default_screen_state(&mut options);
    FRAME_RENDERER.with(|renderer| renderer.borrow_mut().render(options))
}

impl StorybookFrameRenderer {
    pub(in super::super) fn new() -> Self {
        let catalog = StoryCatalog;
        let examples = catalog.examples();
        Self {
            light: ThemeFrameCache::new(ThemeSnapshot::light(), &examples),
            dark: ThemeFrameCache::new(ThemeSnapshot::dark(), &examples),
            examples,
            content_cache: None,
            content_renders: 0,
            content_cache_hits: 0,
        }
    }

    pub(in super::super) fn render(&mut self, options: StorybookRenderOptions<'_>) -> Canvas {
        self.render_for_scale(options, 1.0)
    }

    pub(in super::super) fn render_for_scale(
        &mut self,
        mut options: StorybookRenderOptions<'_>,
        scale_factor: f32,
    ) -> Canvas {
        apply_preset_default_screen_state(&mut options);
        let key = ContentFrameKey::from_options_scaled(&options, scale_factor);
        if let Some(cache) = self.content_cache.as_ref().filter(|cache| cache.key == key) {
            self.content_cache_hits += 1;
            let background = self.theme_cache(options.theme_id).background();
            return cache
                .canvas
                .viewport_y(options.scroll_y, VIEWPORT_HEIGHT, background);
        }

        let mut content_options = options.clone();
        content_options.scroll_y = 0;
        content_options.panel_scroll.root_x = 0;
        content_options.panel_scroll.root_y = 0;
        let (canvas, background) = {
            let theme = self.theme_cache(options.theme_id);
            (
                theme.render_content(&self.examples, &content_options, scale_factor),
                theme.background(),
            )
        };
        let viewport = canvas.viewport_y(options.scroll_y, VIEWPORT_HEIGHT, background);
        self.content_renders += 1;
        self.content_cache = Some(ContentFrameCache { key, canvas });
        viewport
    }

    pub(super) fn theme_cache(&self, theme_id: &str) -> &ThemeFrameCache {
        if theme_id == "light" {
            return &self.light;
        }
        &self.dark
    }

    #[cfg(test)]
    pub(in super::super) fn stats(&self) -> StorybookFrameRendererStats {
        StorybookFrameRendererStats {
            theme_caches: 2,
            content_renders: self.content_renders,
            content_cache_hits: self.content_cache_hits,
        }
    }
}

pub(in super::super) fn render_storybook_canvas_with_screen_state(
    theme_id: &str,
    selected_page: &str,
    preset_index: usize,
    screen_state: StorybookScreenState,
) -> Canvas {
    render_storybook_canvas_with_options(StorybookRenderOptions {
        theme_id,
        selected_page,
        selected_instance_id: super::super::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index,
        preset_tab_scroll_x: preset_tab_scroll::active_index_scroll_x(selected_page, preset_index),
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: PanelScrollOffsets::default(),
        tree_expansion: TreeExpansionState::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state,
    })
}
