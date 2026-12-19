use super::{HEIGHT, StorybookFrameRenderer, StorybookRenderOptions, WIDTH};
use crate::DEFAULT_STORYBOOK_PAGE;
use crate::visual::layout_metrics::SCROLL_STEP;
use crate::visual::navigation_tree::TreeExpansionState;
use crate::visual::panel_scroll_state::PanelScrollOffsets;
use crate::visual::screen_state::StorybookScreenState;

#[test]
fn frame_renderer_reuses_static_assets_and_content_for_root_scroll_frames() {
    let mut renderer = StorybookFrameRenderer::new();
    let screen_state = StorybookScreenState::default();
    renderer.render(options(
        0,
        PanelScrollOffsets::default(),
        screen_state.clone(),
    ));

    let panel_scroll = PanelScrollOffsets {
        root_y: SCROLL_STEP,
        ..PanelScrollOffsets::default()
    };
    renderer.render(options(SCROLL_STEP, panel_scroll, screen_state));

    let stats = renderer.stats();
    assert_eq!(2, stats.theme_caches);
    assert_eq!(1, stats.content_renders);
    assert_eq!(1, stats.content_cache_hits);
}

#[test]
fn render_for_scale_keeps_logical_size_and_scales_physical_size() {
    let mut renderer = StorybookFrameRenderer::new();
    let screen_state = StorybookScreenState::default();
    let options = options(0, PanelScrollOffsets::default(), screen_state);
    let frame = renderer.render_for_scale(options.clone(), 1.0);
    let scaled = renderer.render_for_scale(options, 2.0);

    assert_eq!(WIDTH, frame.logical_width());
    assert_eq!(HEIGHT, frame.logical_height());
    assert_eq!(WIDTH * 2, scaled.width());
    assert_eq!(HEIGHT * 2, scaled.height());
    assert_eq!(frame.logical_width(), scaled.logical_width());
    assert_eq!(frame.logical_height(), scaled.logical_height());
    assert_eq!(2.0, scaled.scale_factor());
}

#[test]
fn frame_renderer_does_not_share_content_cache_across_component_instances() {
    let mut renderer = StorybookFrameRenderer::new();
    let mut primary = options(
        0,
        PanelScrollOffsets::default(),
        StorybookScreenState::default(),
    );
    primary.selected_page = "text-area";
    primary.selected_instance_id = "text-area.primary";
    let mut secondary = primary.clone();
    secondary.selected_instance_id = "text-area.secondary";

    renderer.render(primary);
    renderer.render(secondary);

    let stats = renderer.stats();
    assert_eq!(2, stats.content_renders);
    assert_eq!(0, stats.content_cache_hits);
}

fn options(
    scroll_y: usize,
    panel_scroll: PanelScrollOffsets,
    screen_state: StorybookScreenState,
) -> StorybookRenderOptions<'static> {
    StorybookRenderOptions {
        theme_id: "dark",
        selected_page: DEFAULT_STORYBOOK_PAGE,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: 0,
        preset_tab_scroll_x: 0,
        scroll_y,
        scrollbar_visible: true,
        panel_scroll,
        tree_expansion: TreeExpansionState::default(),
        screen_state,
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
    }
}

#[test]
fn render_for_scale_uses_separate_content_cache_per_scale() {
    let mut renderer = StorybookFrameRenderer::new();
    let screen_state = StorybookScreenState::default();
    let base_options = options(0, PanelScrollOffsets::default(), screen_state);

    renderer.render_for_scale(base_options.clone(), 1.0);
    renderer.render_for_scale(base_options.clone(), 2.0);
    renderer.render_for_scale(base_options.clone(), 1.0);
    renderer.render_for_scale(base_options, 1.0);

    let stats = renderer.stats();
    assert_eq!(3, stats.content_renders);
    assert_eq!(1, stats.content_cache_hits);
}
