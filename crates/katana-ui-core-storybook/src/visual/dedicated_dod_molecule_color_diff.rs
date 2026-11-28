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

pub(super) fn color_picker(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "ColorPicker 22 RGBA + 23 parity",
        &color_picker_blocks(palette, scenario),
        &[
            TextSpec::new(
                m::PX_14,
                m::PX_96,
                m::FONT_8,
                palette.muted,
                "R=64 G=128 B=255 A=204",
            ),
            TextSpec::new(
                m::PX_176,
                m::PX_96,
                m::FONT_8,
                palette.muted,
                color_picker_note(scenario.preset_index),
            ),
        ],
    );
    super::dedicated_dod_status::draw(canvas, text, palette, scenario, x, y);
    draw_hue_bar(canvas, x + m::PX_182, y + m::PX_84);
}

fn color_picker_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; m::PX_16] {
    let appearance = ColorPickerAppearance::from(palette, scenario);
    let [red, green, blue, alpha] = color_slider_blocks(palette);
    let [small, medium, large] = trigger_blocks(&appearance, scenario);
    let [
        panel,
        variant,
        shadow,
        token,
        danger,
        warning,
        success,
        purple,
    ] = color_picker_detail_blocks(&appearance);
    [
        Block::new(
            m::PX_14,
            m::PX_34,
            m::PX_68,
            m::PX_50,
            appearance.preview_color,
        ),
        red,
        green,
        blue,
        alpha,
        small,
        medium,
        large,
        panel,
        variant,
        shadow,
        token,
        danger,
        warning,
        success,
        purple,
    ]
}

fn color_slider_blocks(palette: &VisualPalette) -> [Block; COLOR_SLIDER_COUNT] {
    [
        Block::new(m::PX_90, m::PX_34, m::PX_64, m::PX_8, common::DANGER),
        Block::new(m::PX_90, m::PX_50, m::PX_64, m::PX_8, common::WARN),
        Block::new(m::PX_90, m::PX_66, m::PX_64, m::PX_8, common::PURPLE),
        Block::new(m::PX_90, m::PX_82, m::PX_64, m::PX_8, palette.border),
    ]
}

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

fn color_picker_detail_blocks(
    appearance: &ColorPickerAppearance,
) -> [Block; COLOR_PICKER_DETAIL_BLOCK_COUNT] {
    [
        Block::outlined(
            m::PX_176,
            m::PX_74,
            m::PX_134,
            m::PX_28,
            appearance.floating_panel_fill,
        ),
        Block::new(
            m::PX_28,
            m::PX_48,
            m::PX_18,
            m::PX_18,
            appearance.variant_color,
        ),
        Block::new(
            m::PX_50,
            m::PX_58,
            m::PX_18,
            m::PX_18,
            appearance.variant_shadow,
        ),
        Block::new(m::PX_64, m::PX_42, m::PX_10, m::PX_10, common::TOKEN),
        Block::new(m::PX_182, m::PX_84, m::PX_10, m::PX_8, common::DANGER),
        Block::new(m::PX_192, m::PX_84, m::PX_10, m::PX_8, common::WARN),
        Block::new(m::PX_202, m::PX_84, m::PX_10, m::PX_8, common::SUCCESS),
        Block::new(m::PX_212, m::PX_84, m::PX_10, m::PX_8, common::PURPLE),
    ]
}

fn trigger_block(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color: u32,
    scenario: ScenarioContext<'_>,
) -> Block {
    if scenario.preset_index == TRIGGER_BORDER_PRESET_INDEX {
        return Block::new(x, y, width, height, color);
    }
    Block::outlined(x, y, width, height, color)
}

fn color_picker_note(preset_index: usize) -> &'static str {
    match preset_index {
        VALUE_PRESET_INDEX => "string value mirrors rgba",
        OPEN_PRESET_INDEX => "open panel / close actions",
        HUE_PRESET_INDEX => "hue slider live preview",
        ALPHA_PRESET_INDEX => "alpha slider opacity",
        BLEND_PRESET_INDEX => "blend mode compare",
        COLOR_AREA_PRESET_INDEX => "color plane drag target",
        TRIGGER_SIZE_PRESET_INDEX => "xs sm mid large xlarge",
        TITLE_PRESET_INDEX => "panel title text",
        RGB_MODE_PRESET_INDEX => "rgb mode hides alpha",
        PANEL_SCALE_PRESET_INDEX => "scaled floating panel",
        TRIGGER_BORDER_PRESET_INDEX => "border off / single frame",
        EYEDROPPER_PRESET_INDEX => "eyedropper callback ready",
        READONLY_PRESET_INDEX => "readonly blocks writes",
        DISABLED_PRESET_INDEX => "disabled blocks focus",
        _ => "rgba panel / seamless hue",
    }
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
