use super::dedicated_dod_common::TextSpec;
use super::dedicated_dod_metrics as m;
use super::dedicated_toolbar::{
    ACTION_Y, DENSITY_X, DENSITY_Y, EXPORT_X, KEYCAP_X, KEYCAP_Y, LABEL_COUNT, LABEL_X_OFFSET,
    LABEL_Y_OFFSET, MORE_X, SAVE_X, SEARCH_X, SPLIT_X, STATUS_TEXT_Y_OFFSET, STATUS_X, STATUS_Y,
};
use super::dedicated_toolbar_style::{accelerator_label, action_text, state_label};
use super::palette::VisualPalette;
use super::render_context::ScenarioContext;

const ACTION_LABEL_COUNT: usize = 5;
const STATUS_LABEL_COUNT: usize = 3;

pub(super) fn labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; LABEL_COUNT] {
    let [save, split, search, export, more] = toolbar_action_labels(palette, scenario);
    let [keycap, status, density] = toolbar_status_labels(palette, scenario);
    [save, split, search, export, more, keycap, status, density]
}

fn toolbar_action_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; ACTION_LABEL_COUNT] {
    [
        TextSpec::new(
            SAVE_X + LABEL_X_OFFSET,
            ACTION_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            action_text(palette, scenario),
            "Save",
        ),
        TextSpec::new(
            SPLIT_X + m::PX_6,
            ACTION_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "v",
        ),
        TextSpec::new(
            SEARCH_X + LABEL_X_OFFSET,
            ACTION_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            action_text(palette, scenario),
            "Search",
        ),
        TextSpec::new(
            EXPORT_X + LABEL_X_OFFSET,
            ACTION_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            action_text(palette, scenario),
            "Export",
        ),
        TextSpec::new(
            MORE_X + LABEL_X_OFFSET,
            ACTION_Y + LABEL_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "More",
        ),
    ]
}

fn toolbar_status_labels(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [TextSpec; STATUS_LABEL_COUNT] {
    [
        TextSpec::new(
            KEYCAP_X + LABEL_X_OFFSET,
            KEYCAP_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            accelerator_label(scenario),
        ),
        TextSpec::new(
            STATUS_X + LABEL_X_OFFSET,
            STATUS_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            state_label(scenario),
        ),
        TextSpec::new(
            DENSITY_X + LABEL_X_OFFSET,
            DENSITY_Y + STATUS_TEXT_Y_OFFSET,
            m::FONT_7,
            palette.muted,
            "density",
        ),
    ]
}
