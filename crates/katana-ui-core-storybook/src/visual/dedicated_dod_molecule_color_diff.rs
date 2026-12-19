use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

#[path = "dedicated_dod_molecule_color_diff_appearance.rs"]
mod appearance;

use appearance::ColorPickerAppearance;

const PICKED: u32 = 0x40a6ff;

const VALUE_PRESET_INDEX: usize = 1;

const OPEN_PRESET_INDEX: usize = 2;

const HUE_PRESET_INDEX: usize = 3;

const ALPHA_PRESET_INDEX: usize = 4;

const BLEND_PRESET_INDEX: usize = 5;

const COLOR_AREA_PRESET_INDEX: usize = 6;

const TRIGGER_SIZE_PRESET_INDEX: usize = 7;

const TITLE_PRESET_INDEX: usize = 8;

const RGB_MODE_PRESET_INDEX: usize = 9;

const PANEL_SCALE_PRESET_INDEX: usize = 10;

const TRIGGER_BORDER_PRESET_INDEX: usize = 11;

const EYEDROPPER_PRESET_INDEX: usize = 12;

const READONLY_PRESET_INDEX: usize = 13;

const DISABLED_PRESET_INDEX: usize = 14;

const COLOR_SLIDER_COUNT: usize = 4;

const TRIGGER_COUNT: usize = 3;

const COLOR_PICKER_DETAIL_BLOCK_COUNT: usize = 8;

fn trigger_blocks(
    appearance: &ColorPickerAppearance,
    scenario: ScenarioContext<'_>,
) -> [Block; TRIGGER_COUNT] {
    [
        trigger_block(
            m::PX_174,
            m::PX_32,
            m::PX_22,
            m::PX_22,
            appearance.preview_color,
            scenario,
        ),
        trigger_block(
            m::PX_214,
            m::PX_32,
            m::PX_30,
            m::PX_30,
            appearance.size_marker_color,
            scenario,
        ),
        trigger_block(
            m::PX_258,
            m::PX_32,
            m::PX_38,
            m::PX_38,
            appearance.size_marker_color,
            scenario,
        ),
    ]
}

fn draw_hue_bar(canvas: &mut Canvas, x: usize, y: usize) {
    for (index, color) in [
        common::DANGER,
        m::COLOR_HUE_ORANGE,
        common::WARN,
        common::SUCCESS,
        common::TOKEN,
        m::COLOR_HUE_CYAN,
        m::COLOR_HUE_BLUE,
        common::PURPLE,
    ]
    .iter()
    .enumerate()
    {
        common::fill(
            canvas,
            Rect::new(x + index * m::PX_10, y, m::PX_10, m::PX_8),
            *color,
        );
    }
}

#[path = "dedicated_dod_molecule_color_diff/color_picker_blocks.rs"]
mod color_picker_blocks;
pub(super) use color_picker_blocks::color_picker;
use color_picker_blocks::trigger_block;
