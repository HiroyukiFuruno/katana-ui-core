use super::{
    A11Y_LABEL_PRESET_INDEX, Block, COLOR_TOKEN_PRESET_INDEX, Canvas, ICON_BLOCK_COUNT,
    ICON_LABEL_COUNT, PAINT_POLICY_PRESET_INDEX, PATH_SUMMARY_PRESET_INDEX, Rect,
    SVG_ICON_PRESET_INDEX, SVG_SOURCE_PRESET_INDEX, ScenarioContext, THEME_COLOR_PRESET_INDEX,
    THEME_TOKEN_PRESET_INDEX, TextRenderer, TextSpec, VIEW_BOX_PRESET_INDEX, VisualPalette, common,
    contract_label, icon_specs, m, option_label, preset_label, state_label,
};

pub(in super::super) fn icon_grid(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let status_color = icon_status_color(palette, scenario);
    let blocks = icon_blocks(palette, scenario, status_color);
    let labels = icon_labels(palette, scenario);
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "SVG Icon props",
        &blocks,
        &labels,
    );
    draw_icons(canvas, palette, scenario, x, y, status_color);
}

pub(super) fn icon_status_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        common::SUCCESS
    } else {
        icon_custom_color(palette, scenario)
    }
}

pub(super) fn icon_blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    status_color: u32,
) -> [Block; ICON_BLOCK_COUNT] {
    [
        Block::outlined(m::PX_18, m::PX_36, m::PX_36, m::PX_36, palette.surface),
        Block::outlined(m::PX_62, m::PX_36, m::PX_36, m::PX_36, palette.surface),
        Block::outlined(m::PX_106, m::PX_36, m::PX_36, m::PX_36, palette.surface),
        Block::outlined(m::PX_150, m::PX_36, m::PX_36, m::PX_36, palette.surface),
        Block::new(
            m::PX_212,
            m::PX_38,
            active_bar_width(scenario),
            m::PX_10,
            status_color,
        ),
        Block::new(
            m::PX_212,
            m::PX_58,
            m::PX_96,
            m::PX_10,
            option_track_color(scenario),
        ),
        Block::new(
            m::PX_212,
            m::PX_78,
            m::PX_72,
            m::PX_10,
            paint_policy_color(scenario),
        ),
    ]
}

pub(super) fn icon_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; ICON_LABEL_COUNT] {
    [
        TextSpec::new(m::PX_22, m::PX_78, m::FONT_8, palette.muted, "12"),
        TextSpec::new(m::PX_66, m::PX_78, m::FONT_8, palette.muted, "16"),
        TextSpec::new(m::PX_110, m::PX_78, m::FONT_8, palette.muted, "20"),
        TextSpec::new(m::PX_148, m::PX_78, m::FONT_8, palette.muted, "custom"),
        TextSpec::new(
            m::PX_284,
            m::PX_36,
            m::FONT_9,
            palette.text,
            preset_label(scenario),
        ),
        TextSpec::new(
            m::PX_284,
            m::PX_56,
            m::FONT_9,
            palette.muted,
            option_label(scenario),
        ),
        TextSpec::new(
            m::PX_284,
            m::PX_76,
            m::FONT_9,
            palette.muted,
            state_label(scenario),
        ),
        TextSpec::new(
            m::PX_212,
            m::PX_98,
            m::FONT_8,
            palette.muted,
            contract_label(scenario),
        ),
    ]
}

pub(super) fn draw_icons(
    canvas: &mut Canvas,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
    status_color: u32,
) {
    for (index, (size, color)) in icon_specs(palette, scenario, status_color)
        .iter()
        .enumerate()
    {
        let box_x = x + m::PX_18 + index * m::PX_44;
        let inset = (m::PX_36 - size) / m::PX_2;
        common::cross_icon(canvas, box_x + inset, y + m::PX_36 + inset, *size, *color);
    }
}

pub(super) fn active_bar_width(scenario: ScenarioContext<'_>) -> usize {
    m::PX_16 + scenario.preset_index.min(THEME_TOKEN_PRESET_INDEX) * m::PX_8
}

pub(super) fn icon_custom_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    match scenario.preset_index {
        A11Y_LABEL_PRESET_INDEX => common::SUCCESS,
        THEME_COLOR_PRESET_INDEX | COLOR_TOKEN_PRESET_INDEX => palette.accent,
        SVG_SOURCE_PRESET_INDEX | SVG_ICON_PRESET_INDEX => common::WARN,
        VIEW_BOX_PRESET_INDEX | PATH_SUMMARY_PRESET_INDEX => common::PURPLE,
        PAINT_POLICY_PRESET_INDEX => common::TOKEN,
        THEME_TOKEN_PRESET_INDEX => palette.muted,
        _ => common::WARN,
    }
}

pub(super) fn option_track_color(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index >= SVG_SOURCE_PRESET_INDEX {
        common::TOKEN
    } else {
        common::PURPLE
    }
}

pub(super) fn paint_policy_color(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PAINT_POLICY_PRESET_INDEX {
        common::DANGER
    } else {
        common::WARN
    }
}
