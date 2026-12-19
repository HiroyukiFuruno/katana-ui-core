use super::canvas::Canvas;

use super::layout_metrics::{
    NAV_FIRST_ROW_Y, NAV_ROW_HEIGHT, NAV_ROW_STEP, NAV_ROW_WIDTH, NAV_ROW_X,
    navigation_menu_panel_rect,
};

use super::navigation_guides::{
    GROUP_TEXT_X, NavigationDepth, NavigationGuideContext, PageDepth, SECTION_TEXT_X, disclosure_x,
    draw_row_guides, page_text_x,
};

use super::navigation_icons::draw_disclosure;

pub(super) use super::navigation_render_types::NavigationRenderOptions;

use super::navigation_render_types::{
    NavigationBranchContext, NavigationGuideOptions, NavigationPageContext, NavigationRowContext,
};

use super::navigation_tree::{NavigationRow, visible_rows};

use super::palette::VisualPalette;

use super::panel_layout;

use super::panel_scroll_state::PanelScrollRegion;

use super::text::{TextRenderer, TextVerticalBox};

use crate::catalog::story_map::{StoryGroup, StorySection};

#[path = "navigation_row_renderer.rs"]
mod row_renderer;

use row_renderer::draw_navigation_row;

const NAV_TEXT_SIZE: f32 = 12.0;

const NAV_GROUP_TEXT_SIZE: f32 = 11.0;

const SELECTED_ACCENT_WIDTH: usize = 3;

fn draw_visible_rows(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    options: NavigationRenderOptions<'_>,
    guides: NavigationGuideOptions,
) {
    let rows = visible_rows(options.expansion);
    let viewport = panel_layout::region_layout(PanelScrollRegion::Navigation).content_viewport;
    canvas.with_clip(
        viewport.x,
        viewport.y,
        viewport.width,
        viewport.height,
        &mut |canvas| {
            let first_index = options.scroll_y / NAV_ROW_STEP;
            let row_offset = options.scroll_y % NAV_ROW_STEP;
            let mut row_y = NAV_FIRST_ROW_Y.saturating_sub(row_offset);
            for (row_index, row) in rows.iter().enumerate().skip(first_index) {
                let row_context = NavigationRowContext {
                    rows: &rows,
                    row_index,
                    y: row_y,
                };
                draw_navigation_row(canvas, text, palette, row, options, guides, row_context);
                row_y += NAV_ROW_STEP;
            }
        },
    );
}

fn draw_navigation_panel(canvas: &mut Canvas, palette: &VisualPalette) {
    let panel = navigation_menu_panel_rect();
    canvas.fill_rect(panel.x, panel.y, panel.width, panel.height, palette.panel);
    canvas.stroke_rect(panel.x, panel.y, panel.width, panel.height, palette.border);
}

fn draw_page_guides(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    context: NavigationPageContext<'_>,
) {
    if context.guides.show_lines {
        let depth = match context.depth {
            PageDepth::Sectionless => NavigationDepth::Section,
            PageDepth::Section => NavigationDepth::Page,
        };
        draw_row_guides(
            canvas,
            palette,
            NavigationGuideContext {
                row_depth: depth,
                show_text_connector: context.guides.show_text_connectors,
                draw_horizontal_connector: false,
                rows: context.row.rows,
                row_index: context.row.row_index,
                row_y: context.row.y,
            },
        );
    }
}

#[path = "navigation/draw_page.rs"]
mod draw_page;
pub(super) use draw_page::draw;
use draw_page::{draw_group, draw_page, draw_section};
