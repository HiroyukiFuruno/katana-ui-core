use super::canvas::Canvas;
use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};
use super::dedicated_dod_metrics as m;
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;
use super::text::TextRenderer;

#[path = "dedicated_dod_atom_text_grid_content.rs"]
mod text_grid_content;
use text_grid_content::TextGridContent;

const THEME_LIGHT_PRESET_INDEX: usize = 1;
const THEME_CONTRAST_PRESET_INDEX: usize = 2;
const THEME_ACCENT_PRESET_INDEX: usize = 3;
const LIGHT_BACKGROUND: u32 = 0xf8fafc;
const LIGHT_SURFACE: u32 = 0xe2e8f0;
const LIGHT_PANEL: u32 = 0xffffff;
const LIGHT_BORDER: u32 = 0x94a3b8;
const CONTRAST_BACKGROUND: u32 = 0x111827;
const CONTRAST_SURFACE: u32 = 0x4338ca;
const CONTRAST_PANEL: u32 = 0xf59e0b;
const CONTRAST_BORDER: u32 = 0xef4444;
const TEXT_GRID_BLOCK_COUNT: usize = 4;
const TEXT_GRID_LABEL_COUNT: usize = 9;
const TEXT_GRID_PRIMARY_LABEL_COUNT: usize = 6;
const TEXT_GRID_FOOTER_LABEL_COUNT: usize = 3;
pub(super) fn theme(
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

fn theme_preview_tokens(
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

fn interactive_theme_preview_tokens(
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
pub(super) fn text_grid(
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

fn text_grid_blocks(code_fill: u32) -> [Block; TEXT_GRID_BLOCK_COUNT] {
    [
        Block::new(m::PX_16, m::PX_30, m::PX_66, m::PX_12, code_fill),
        Block::new(m::PX_16, m::PX_44, m::PX_66, m::PX_12, code_fill),
        Block::new(m::PX_16, m::PX_58, m::PX_66, m::PX_12, code_fill),
        Block::new(m::PX_16, m::PX_72, m::PX_66, m::PX_12, code_fill),
    ]
}

fn text_grid_labels(
    palette: &VisualPalette,
    content: &TextGridContent,
) -> [TextSpec; TEXT_GRID_LABEL_COUNT] {
    let [heading_label, heading, body_label, body, code_label, code] =
        text_grid_primary_labels(palette, content);
    let [muted_label, muted, footer] = text_grid_footer_labels(palette);
    [
        heading_label,
        heading,
        body_label,
        body,
        code_label,
        code,
        muted_label,
        muted,
        footer,
    ]
}

fn text_grid_primary_labels(
    palette: &VisualPalette,
    content: &TextGridContent,
) -> [TextSpec; TEXT_GRID_PRIMARY_LABEL_COUNT] {
    [
        TextSpec::new(m::PX_22, m::PX_32, m::FONT_8, palette.muted, "heading"),
        TextSpec::new(
            m::PX_92,
            m::PX_31,
            m::FONT_13,
            content.heading_color,
            "Heading",
        ),
        TextSpec::new(m::PX_22, m::PX_46, m::FONT_8, palette.muted, "body"),
        TextSpec::new(
            m::PX_92,
            content.body_y,
            content.body_size,
            content.body_color,
            content.body_value,
        ),
        TextSpec::new(m::PX_22, m::PX_60, m::FONT_8, palette.muted, "code"),
        TextSpec::new(
            m::PX_92,
            m::PX_59,
            m::FONT_9,
            content.code_color,
            content.code_value,
        ),
    ]
}

fn text_grid_footer_labels(palette: &VisualPalette) -> [TextSpec; TEXT_GRID_FOOTER_LABEL_COUNT] {
    [
        TextSpec::new(m::PX_22, m::PX_74, m::FONT_8, palette.muted, "muted"),
        TextSpec::new(m::PX_92, m::PX_73, m::FONT_9, palette.muted, "Muted UI 🔷"),
        TextSpec::new(
            m::PX_16,
            m::PX_96,
            m::FONT_8,
            palette.muted,
            "English / 日本語 / emoji aligned",
        ),
    ]
}
