use super::dedicated_dod_common::TextSpec;
use super::dedicated_dod_metrics as m;
use super::dedicated_hover_card::{
    ACTION_X, ACTION_Y, ANCHOR_X, ANCHOR_Y, CARD_Y, FIRST_LABEL_Y_OFFSET, LABEL_GAP, STATUS_TEXT_X,
    STATUS_TEXT_Y, STATUS_WIDTH, STATUS_X, STATUS_Y, TITLE_X_OFFSET, action_label, action_text,
    anchor_label, anchor_text, body_label, card_text, card_x, footer_label, state_label,
};
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;

const LABEL_COUNT: usize = 7;

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    [
        anchor_spec(palette, scenario),
        title_spec(palette, scenario),
        body_spec(palette, scenario),
        footer_spec(palette, scenario),
        action_spec(palette, scenario),
        action_state_spec(palette, scenario),
        panel_state_spec(palette, scenario),
    ]
}

fn anchor_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        ANCHOR_X + TITLE_X_OFFSET,
        ANCHOR_Y + FIRST_LABEL_Y_OFFSET,
        m::FONT_8,
        anchor_text(palette, scenario),
        anchor_label(scenario),
    )
}

fn title_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        card_x(scenario) + TITLE_X_OFFSET,
        CARD_Y + FIRST_LABEL_Y_OFFSET,
        m::FONT_9,
        card_text(palette, scenario),
        "Capability",
    )
}

fn body_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        card_x(scenario) + TITLE_X_OFFSET,
        CARD_Y + FIRST_LABEL_Y_OFFSET + LABEL_GAP,
        m::FONT_8,
        card_text(palette, scenario),
        body_label(scenario),
    )
}

fn footer_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        card_x(scenario) + TITLE_X_OFFSET,
        CARD_Y + FIRST_LABEL_Y_OFFSET + LABEL_GAP + LABEL_GAP,
        m::FONT_8,
        card_text(palette, scenario),
        footer_label(scenario),
    )
}

fn action_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        ACTION_X + STATUS_TEXT_X,
        ACTION_Y + STATUS_TEXT_Y,
        m::FONT_7,
        action_text(palette, scenario),
        "Configure",
    )
}

fn action_state_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        STATUS_X + STATUS_TEXT_X,
        STATUS_Y + STATUS_TEXT_Y,
        m::FONT_7,
        palette.muted,
        action_label(scenario),
    )
}

fn panel_state_spec(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> TextSpec {
    label(
        STATUS_X + STATUS_WIDTH + STATUS_TEXT_X,
        STATUS_Y + STATUS_TEXT_Y,
        m::FONT_7,
        palette.muted,
        state_label(scenario),
    )
}

fn label(x: usize, y: usize, font_size: f32, color: u32, text: &'static str) -> TextSpec {
    TextSpec::new(x, y, font_size, color, text)
}
