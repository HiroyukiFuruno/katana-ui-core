use super::canvas::Canvas;

use super::navigation_tree::TreeExpansionState;

use super::palette::VisualPalette;

use super::panel_scroll_state::PanelScrollOffsets;

use super::preset_tab_scroll;

use super::render_cache::{ContentFrameCache, ContentFrameKey};

use super::render_context::{RenderContext, ScenarioContext, ShellContext};

use super::render_preset_defaults::apply_preset_default_screen_state;

use super::screen_state::StorybookScreenState;

use super::shell;

use super::text::TextRenderer;

use crate::DEFAULT_STORYBOOK_PAGE;

use crate::catalog::StoryCatalog;

use crate::catalog::StoryExample;

use crate::panel::StorybookPanel;

use katana_ui_core::facade::UiCoreFacade;

use katana_ui_core::render_model::UiTree;

use katana_ui_core::theme::ThemeSnapshot;

use std::cell::RefCell;

pub(super) const WIDTH: usize = 1440;

pub(super) const VIEWPORT_HEIGHT: usize = 920;

pub(super) const CANVAS_HEIGHT: usize = 3840;

pub(super) const HEIGHT: usize = VIEWPORT_HEIGHT;

pub(super) const FRAME_DELAY_MS: u64 = 16;

#[derive(Clone)]
pub(super) struct StorybookRenderOptions<'a> {
    pub(super) theme_id: &'a str,
    pub(super) selected_page: &'a str,
    pub(super) selected_instance_id: &'static str,
    pub(super) preset_index: usize,
    pub(super) preset_tab_scroll_x: usize,
    pub(super) scroll_y: usize,
    pub(super) scrollbar_visible: bool,
    pub(super) panel_scroll: PanelScrollOffsets,
    pub(super) tree_expansion: TreeExpansionState,
    pub(super) screen_state: StorybookScreenState,
    pub(super) show_navigation_lines: bool,
    pub(super) show_navigation_text_connectors: bool,
}

thread_local! {
    static FRAME_RENDERER: RefCell<StorybookFrameRenderer> =
        RefCell::new(StorybookFrameRenderer::new());
}

pub(super) struct StorybookFrameRenderer {
    examples: Vec<StoryExample>,
    light: ThemeFrameCache,
    dark: ThemeFrameCache,
    content_cache: Option<ContentFrameCache>,
    content_renders: usize,
    content_cache_hits: usize,
}

struct ThemeFrameCache {
    palette: VisualPalette,
    tree: UiTree,
    text: TextRenderer,
    code_text: TextRenderer,
}

impl ThemeFrameCache {
    fn new(theme: ThemeSnapshot, examples: &[StoryExample]) -> Self {
        let facade = UiCoreFacade::new(theme.clone());
        let palette = VisualPalette::from_theme(facade.theme());
        let tree = StorybookPanel::new(theme).build(examples);
        let text = TextRenderer::load(&facade, facade.default_font_role());
        let code_text = TextRenderer::load(&facade, "code");
        Self {
            palette,
            tree,
            text,
            code_text,
        }
    }

    fn render_content(
        &self,
        examples: &[StoryExample],
        options: &StorybookRenderOptions<'_>,
        scale_factor: f32,
    ) -> Canvas {
        let mut canvas =
            Canvas::new_scaled(WIDTH, CANVAS_HEIGHT, scale_factor, self.palette.background);
        let render = RenderContext {
            text: &self.text,
            code_text: &self.code_text,
            examples,
            palette: &self.palette,
        };
        let scenario = ScenarioContext {
            selected_page: options.selected_page,
            selected_instance_id: super::window_interaction::component_instance_id_for_page(
                options.selected_page,
                options.selected_instance_id,
            ),
            preset_index: options.preset_index,
            preset_tab_scroll_x: options.preset_tab_scroll_x,
            tree_expansion: options.tree_expansion,
            scrollbar_visible: options.scrollbar_visible,
            panel_scroll: options.panel_scroll,
            show_navigation_lines: options.show_navigation_lines,
            show_navigation_text_connectors: options.show_navigation_text_connectors,
            screen_state: &options.screen_state,
        };
        shell::draw(
            &mut canvas,
            ShellContext {
                root: self.tree.root(),
                render,
                scenario,
            },
        );
        canvas
    }

    fn background(&self) -> u32 {
        self.palette.background
    }
}

#[cfg(test)]
#[path = "render/tests.rs"]
mod tests;

#[path = "render/storybook_canvas_render.rs"]
mod storybook_canvas_render;
pub(super) use storybook_canvas_render::{
    render_storybook_canvas, render_storybook_canvas_for, render_storybook_canvas_for_preset,
    render_storybook_canvas_scrolled, render_storybook_canvas_with_options,
    render_storybook_canvas_with_screen_state,
};
