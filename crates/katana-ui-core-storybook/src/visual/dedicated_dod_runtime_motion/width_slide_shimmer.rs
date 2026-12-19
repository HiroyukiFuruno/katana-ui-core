use super::{
    BLOCK_COUNT, Block, Canvas, FORCE_IGNORE_PRESET, LABEL_COUNT, PER_MOLECULE_PRESET,
    REDUCED_PRESET, Rect, ScenarioContext, TextRenderer, TextSpec, VisualPalette, common, m,
    policy_label, scale_fill, state_label,
};

pub(in super::super) fn motion(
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
        "Motion primitives",
        &blocks(palette, scenario),
        &labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::new(
            m::PX_22,
            m::PX_38,
            fade_width(scenario),
            m::PX_12,
            primary_fill(palette, scenario),
        ),
        Block::outlined(
            m::PX_22,
            m::PX_60,
            m::PX_198,
            m::PX_12,
            slide_track(palette, scenario),
        ),
        Block::new(
            slide_offset(scenario),
            m::PX_62,
            m::PX_44,
            m::PX_8,
            primary_fill(palette, scenario),
        ),
        Block::outlined(
            m::PX_258,
            m::PX_38,
            scale_size(scenario),
            scale_size(scenario),
            scale_fill(palette, scenario),
        ),
        Block::new(
            m::PX_258,
            m::PX_92,
            shimmer_width(scenario),
            m::PX_10,
            shimmer_fill(palette, scenario),
        ),
    ]
}

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        TextSpec::new(
            m::PX_34,
            m::PX_82,
            m::FONT_9,
            palette.muted,
            primitive_label(scenario),
        ),
        TextSpec::new(
            m::PX_198,
            m::PX_82,
            m::FONT_9,
            palette.muted,
            policy_label(scenario),
        ),
        TextSpec::new(
            m::PX_34,
            m::PX_108,
            m::FONT_9,
            palette.muted,
            state_label(scenario),
        ),
    ]
}

pub(super) fn fade_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == REDUCED_PRESET {
        return m::PX_80;
    }
    if scenario.preset_index == PER_MOLECULE_PRESET {
        return m::PX_176;
    }
    m::PX_134
}

pub(super) fn slide_offset(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == FORCE_IGNORE_PRESET {
        return m::PX_118;
    }
    if scenario.screen_state.has_widget_action() {
        return m::PX_142;
    }
    m::PX_54
}

pub(super) fn scale_size(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == REDUCED_PRESET {
        return m::PX_34;
    }
    m::PX_44
}

pub(super) fn shimmer_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == PER_MOLECULE_PRESET {
        return m::PX_150;
    }
    m::PX_96
}

pub(super) fn primary_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.live.runtime_structured.motion.focused {
        return common::TOKEN;
    }
    if scenario.screen_state.has_settings_override() || scenario.screen_state.has_widget_action() {
        return common::SUCCESS;
    }
    if scenario.preset_index == FORCE_IGNORE_PRESET {
        return common::WARN;
    }
    palette.accent
}

pub(super) fn slide_track(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.live.runtime_structured.motion.hovered {
        return common::SUCCESS;
    }
    if scenario.preset_index == REDUCED_PRESET {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn shimmer_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PER_MOLECULE_PRESET {
        return common::TOKEN;
    }
    palette.panel
}

pub(super) fn primitive_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == PER_MOLECULE_PRESET {
        return "primitive=shimmer";
    }
    "primitive=fade+slide"
}
