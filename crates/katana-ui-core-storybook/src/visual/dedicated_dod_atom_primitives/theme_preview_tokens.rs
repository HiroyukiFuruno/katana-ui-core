use super::{
    Block, CONTRAST_BACKGROUND, CONTRAST_BORDER, CONTRAST_PANEL, CONTRAST_SURFACE, Canvas,
    LIGHT_BACKGROUND, LIGHT_BORDER, LIGHT_PANEL, LIGHT_SURFACE, Rect, ScenarioContext,
    THEME_ACCENT_PRESET_INDEX, THEME_CONTRAST_PRESET_INDEX, THEME_LIGHT_PRESET_INDEX,
    TextGridContent, TextRenderer, TextSpec, VisualPalette, common, m, text_grid_blocks,
    text_grid_labels,
};

pub(in super::super) fn theme(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let uses_success_accent = scenario.screen_state.has_settings_override()
        || scenario.screen_state.live.theme_tokens.hovered()
        || scenario.screen_state.live.theme_tokens.focused()
        || scenario
            .screen_state
            .live
            .theme_tokens
            .keyboard_selected_light()
        || scenario.screen_state.live.theme_tokens.resized();
    let accent = if uses_success_accent {
        common::SUCCESS
    } else if scenario.preset_index == THEME_ACCENT_PRESET_INDEX {
        common::WARN
    } else {
        palette.accent
    };
    let (background, surface, panel, border, token, label) =
        theme_preview_tokens(palette, scenario);
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Theme / Panel theme",
        &[
            Block::outlined(m::PX_16, m::PX_34, m::PX_72, m::PX_38, background),
            Block::outlined(m::PX_98, m::PX_34, m::PX_72, m::PX_38, surface),
            Block::outlined(m::PX_180, m::PX_34, m::PX_72, m::PX_38, panel),
            Block::new(m::PX_16, m::PX_84, m::PX_18, m::PX_12, accent),
            Block::new(m::PX_40, m::PX_84, m::PX_18, m::PX_12, border),
            Block::new(m::PX_64, m::PX_84, m::PX_18, m::PX_12, token),
            Block::new(m::PX_88, m::PX_84, m::PX_18, m::PX_12, common::PURPLE),
            Block::new(m::PX_112, m::PX_84, m::PX_18, m::PX_12, common::WARN),
        ],
        &[
            TextSpec::new(m::PX_24, m::PX_46, m::FONT_9, palette.text, "nav"),
            TextSpec::new(m::PX_110, m::PX_46, m::FONT_9, palette.text, "preview"),
            TextSpec::new(m::PX_190, m::PX_46, m::FONT_9, palette.text, "inspector"),
            TextSpec::new(m::PX_174, m::PX_84, m::FONT_9, palette.text, label),
        ],
    );
}

pub(super) fn theme_preview_tokens(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> (u32, u32, u32, u32, u32, &'static str) {
    match scenario.preset_index {
        THEME_LIGHT_PRESET_INDEX => (
            LIGHT_BACKGROUND,
            LIGHT_SURFACE,
            LIGHT_PANEL,
            LIGHT_BORDER,
            common::TOKEN,
            "preset: light token ramp",
        ),
        THEME_CONTRAST_PRESET_INDEX => (
            CONTRAST_BACKGROUND,
            CONTRAST_SURFACE,
            CONTRAST_PANEL,
            CONTRAST_BORDER,
            common::PURPLE,
            "preset: contrast surface",
        ),
        THEME_ACCENT_PRESET_INDEX => (
            palette.background,
            palette.surface,
            palette.panel,
            common::WARN,
            common::SUCCESS,
            "preset: accent override",
        ),
        _ => interactive_theme_preview_tokens(palette, scenario),
    }
}

pub(super) fn interactive_theme_preview_tokens(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> (u32, u32, u32, u32, u32, &'static str) {
    let theme = &scenario.screen_state.live.theme_tokens;
    if theme.keyboard_selected_light() {
        (
            LIGHT_BACKGROUND,
            LIGHT_SURFACE,
            LIGHT_PANEL,
            LIGHT_BORDER,
            common::SUCCESS,
            "keyboard: light token",
        )
    } else if theme.resized() {
        (
            palette.background,
            palette.surface,
            palette.panel,
            palette.border,
            common::WARN,
            "resize: spacing token",
        )
    } else if theme.focused() {
        (
            palette.background,
            palette.surface,
            palette.panel,
            common::SUCCESS,
            common::TOKEN,
            "focus: token swatch",
        )
    } else if theme.hovered() {
        (
            palette.background,
            palette.surface,
            palette.panel,
            palette.border,
            common::SUCCESS,
            "hover: accent token",
        )
    } else {
        (
            palette.background,
            palette.surface,
            palette.panel,
            palette.border,
            common::TOKEN,
            "theme action: light -> dark",
        )
    }
}

pub(in super::super) fn text_grid(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    let content = TextGridContent::from(palette, scenario);
    common::preview(
        canvas,
        text,
        palette,
        Rect::new(x, y, m::PX_0, m::PX_0),
        "Text roles / mixed script",
        &text_grid_blocks(content.code_fill),
        &text_grid_labels(palette, &content),
    );
}
