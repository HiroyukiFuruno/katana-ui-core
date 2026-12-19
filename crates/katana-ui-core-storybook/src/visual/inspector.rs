use super::button_options;

use super::canvas::Canvas;

use super::layout_metrics::{INSPECTOR_HEIGHT, INSPECTOR_WIDTH, INSPECTOR_X, INSPECTOR_Y};

use super::palette::VisualPalette;

use super::panel_layout;

use super::panel_options;

use super::panel_scroll_state;

use super::panel_scroll_state::PanelScrollRegion;

use super::render_context::{RenderContext, ScenarioContext};

use super::text::TextRenderer;

use super::{inspector_rows, inspector_rows::settings_title};

use crate::catalog::StoryExample;

use katana_ui_core::render_model::UiNode;

const SECTION_X: usize = INSPECTOR_X + 18;

const SECTION_WIDTH: usize = INSPECTOR_WIDTH - 36;

const TITLE_Y: usize = INSPECTOR_Y + 18;

const SUBTITLE_Y: usize = INSPECTOR_Y + 44;

const FIRST_SECTION_Y: usize = INSPECTOR_Y + 78;

const SECTION_GAP: usize = 18;

const ROW_HEIGHT: usize = 24;

const TEXT_X: usize = SECTION_X + 10;

const TITLE_SIZE: f32 = 17.0;

const META_SIZE: f32 = 11.0;

const BODY_SIZE: f32 = 12.0;

const CODE_SIZE: f32 = 10.5;

const SECTION_HEADER_HEIGHT: usize = 38;

const SECTION_ACCENT_WIDTH: usize = 4;

const SECTION_TITLE_Y_OFFSET: usize = 12;

const FIRST_ROW_Y_OFFSET: usize = 34;

fn draw_scrollable_sections(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    selected: Option<(&UiNode, &StoryExample)>,
    scenario: ScenarioContext<'_>,
) {
    let palette = render.palette;
    let viewport = panel_layout::region_layout(PanelScrollRegion::Inspector).content_viewport;
    canvas.with_clip(
        viewport.x,
        viewport.y,
        viewport.width,
        viewport.height,
        &mut |canvas| {
            let max_inspector_y = panel_scroll_state::PanelScrollOverflowModel::max_scroll_y_for(
                PanelScrollRegion::Inspector,
                scenario.selected_page,
                scenario.tree_expansion,
            );
            let mut y = FIRST_SECTION_Y.saturating_sub(
                scenario
                    .panel_scroll
                    .offset_with_max(PanelScrollRegion::Inspector, max_inspector_y),
            );
            let Some((node, example)) = selected else {
                draw_section(canvas, render.text, palette, "No selection", &[], y);
                return;
            };

            y = draw_settings(canvas, render, node, example, scenario, y);
            y = draw_state(canvas, render, node, scenario, y + SECTION_GAP);
            y = draw_history(canvas, render, example, scenario, y + SECTION_GAP);
            draw_quality(canvas, render.text, palette, scenario, y + SECTION_GAP);
        },
    );
}

#[path = "inspector/draw.rs"]
mod draw;
pub(super) use draw::draw;
use draw::{draw_history, draw_quality, draw_section, draw_settings, draw_state};
