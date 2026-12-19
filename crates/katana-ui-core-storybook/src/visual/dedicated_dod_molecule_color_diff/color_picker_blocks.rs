use super::{
    ALPHA_PRESET_INDEX, BLEND_PRESET_INDEX, Block, COLOR_AREA_PRESET_INDEX,
    COLOR_PICKER_DETAIL_BLOCK_COUNT, COLOR_SLIDER_COUNT, Canvas, ColorPickerAppearance,
    DISABLED_PRESET_INDEX, EYEDROPPER_PRESET_INDEX, HUE_PRESET_INDEX, OPEN_PRESET_INDEX,
    PANEL_SCALE_PRESET_INDEX, READONLY_PRESET_INDEX, RGB_MODE_PRESET_INDEX, Rect, ScenarioContext,
    TITLE_PRESET_INDEX, TRIGGER_BORDER_PRESET_INDEX, TRIGGER_SIZE_PRESET_INDEX, TextRenderer,
    TextSpec, VALUE_PRESET_INDEX, VisualPalette, common, draw_hue_bar, m, trigger_blocks,
};

pub(in super::super) fn color_picker(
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
    super::super::dedicated_dod_status::draw(canvas, text, palette, scenario, x, y);
    draw_hue_bar(canvas, x + m::PX_182, y + m::PX_84);
}

pub(super) fn color_picker_blocks(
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

pub(super) fn color_slider_blocks(palette: &VisualPalette) -> [Block; COLOR_SLIDER_COUNT] {
    [
        Block::new(m::PX_90, m::PX_34, m::PX_64, m::PX_8, common::DANGER),
        Block::new(m::PX_90, m::PX_50, m::PX_64, m::PX_8, common::WARN),
        Block::new(m::PX_90, m::PX_66, m::PX_64, m::PX_8, common::PURPLE),
        Block::new(m::PX_90, m::PX_82, m::PX_64, m::PX_8, palette.border),
    ]
}

pub(super) fn color_picker_detail_blocks(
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

pub(super) fn trigger_block(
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

pub(super) fn color_picker_note(preset_index: usize) -> &'static str {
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
