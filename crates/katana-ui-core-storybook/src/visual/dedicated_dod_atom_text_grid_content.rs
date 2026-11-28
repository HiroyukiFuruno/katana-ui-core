use super::{ScenarioContext, VisualPalette, m};

const MIXED_SCRIPT: usize = 1;
const EMPTY: usize = 2;
const THEME_COLOR: usize = 3;
const WRAP: usize = 4;
const COLOR_TOKEN: usize = 5;
const LINE_METRICS: usize = 6;
const VERTICAL_CENTER: usize = 7;
const RICH_SPANS: usize = 8;

pub(super) struct TextGridContent {
    pub(super) heading_color: u32,
    pub(super) body_value: &'static str,
    pub(super) body_color: u32,
    pub(super) code_value: &'static str,
    pub(super) code_fill: u32,
    pub(super) code_color: u32,
    pub(super) body_y: usize,
    pub(super) body_size: f32,
}

impl TextGridContent {
    pub(super) fn from(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> Self {
        let preset = scenario.preset_index;
        let (body_color, code_fill, code_color, body_y, body_size) =
            text_grid_style(palette, preset);
        Self {
            heading_color: heading_color(palette, scenario),
            body_value: body_value(preset),
            body_color,
            code_value: code_value(preset),
            code_fill,
            code_color,
            body_y,
            body_size,
        }
    }
}

fn heading_color(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        palette.accent
    } else {
        palette.text
    }
}

fn body_value(preset: usize) -> &'static str {
    match preset {
        MIXED_SCRIPT => "日本語 Body 🔷",
        EMPTY => "",
        THEME_COLOR => "Theme color",
        WRAP => "Wrapped body line",
        COLOR_TOKEN => "Accent token",
        LINE_METRICS => "Line height 18",
        VERTICAL_CENTER => "Centered text",
        RICH_SPANS => "Bold + code span",
        _ => "本文 Body",
    }
}

fn code_value(preset: usize) -> &'static str {
    match preset {
        EMPTY => "empty string is visible",
        WRAP => "wrap: soft -> hard",
        LINE_METRICS => "baseline: +2 px",
        VERTICAL_CENTER => "centered: true",
        RICH_SPANS => "span[0]=strong span[1]=code",
        _ => "let value = \"日本語\";",
    }
}

fn text_grid_style(palette: &VisualPalette, preset: usize) -> (u32, u32, u32, usize, f32) {
    let body_color = if matches!(preset, THEME_COLOR | COLOR_TOKEN) {
        palette.accent
    } else {
        palette.text
    };
    let code_fill = if matches!(preset, WRAP | RICH_SPANS) {
        palette.accent
    } else {
        palette.code_background
    };
    let code_color = if preset == COLOR_TOKEN {
        palette.accent
    } else {
        palette.text
    };
    let (body_y, body_size) = if preset == LINE_METRICS {
        (m::PX_48, m::FONT_13)
    } else {
        (m::PX_45, m::FONT_10)
    };
    (body_color, code_fill, code_color, body_y, body_size)
}
