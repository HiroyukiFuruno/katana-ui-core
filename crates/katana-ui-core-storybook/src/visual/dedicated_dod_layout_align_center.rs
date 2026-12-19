use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const BASELINE_PRESET_INDEX: usize = 1;

const MIXED_TEXT_PRESET_INDEX: usize = 2;

const THEME_ALIGN_PRESET_INDEX: usize = 3;

const STAGE_X: usize = m::PX_16;

const STAGE_Y: usize = m::PX_36;

const STAGE_WIDTH: usize = m::PX_252;

const STAGE_HEIGHT: usize = m::PX_74;

const CENTER_LINE_X: usize = m::PX_142;

const CENTER_LINE_Y: usize = m::PX_72;

const CHILD_WIDTH: usize = m::PX_78;

const MIXED_CHILD_WIDTH: usize = m::PX_112;

const CHILD_HEIGHT: usize = m::PX_24;

const CHILD_Y: usize = m::PX_60;

const BASELINE_CHILD_Y: usize = m::PX_66;

const LABEL_X: usize = m::PX_284;

const STATUS_Y: usize = m::PX_88;

const STATUS_WIDTH: usize = m::PX_92;

const STATUS_HEIGHT: usize = m::PX_18;

const STATUS_GAP: usize = m::PX_8;

const STATUS_TEXT_X: usize = m::PX_6;

const STATUS_TEXT_Y: usize = m::PX_4;

const ALIGN_BLOCK_COUNT: usize = 6;

const ALIGN_LABEL_COUNT: usize = 4;

const STATUS_LABEL_COUNT: usize = 3;

fn draw_status(
    canvas: &mut Canvas,
    text: &TextRenderer,
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
    x: usize,
    y: usize,
) {
    for (index, label) in status_labels(scenario).into_iter().enumerate() {
        let row_x = x + STAGE_X + index * (STATUS_WIDTH + STATUS_GAP);
        canvas.fill_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.panel,
        );
        canvas.stroke_rect(
            row_x,
            y + STATUS_Y,
            STATUS_WIDTH,
            STATUS_HEIGHT,
            palette.border,
        );
        text.draw(
            canvas,
            label,
            row_x + STATUS_TEXT_X,
            y + STATUS_Y + STATUS_TEXT_Y,
            m::FONT_7,
            palette.muted,
        );
    }
}

fn status_labels(scenario: ScenarioContext<'_>) -> [&'static str; STATUS_LABEL_COUNT] {
    if scenario.screen_state.live.layout.is_page("align-center")
        && scenario.screen_state.live.layout.hovered()
    {
        return ["action hover", "event hover", "state center"];
    }
    if scenario.screen_state.live.layout.is_page("align-center")
        && scenario.screen_state.live.layout.focused()
    {
        return ["action focus", "event focus", "state center"];
    }
    if scenario.screen_state.live.layout.is_page("align-center")
        && scenario.screen_state.live.layout.resized()
    {
        return ["action resize", "event layout", "state center"];
    }
    if scenario.screen_state.live.layout.is_page("align-center") {
        return ["action key", "event center", "state center"];
    }
    if scenario.screen_state.has_settings_override() {
        return ["action align", "event center", "state override"];
    }
    ["action ready", "event ready", "state idle"]
}

#[cfg(test)]
mod tests {
    use super::status_labels;
    use crate::visual::render_context::ScenarioContext;
    use crate::visual::screen_state::StorybookScreenState;

    #[test]
    fn settings_override_is_reported_outside_the_active_page() {
        let state = StorybookScreenState {
            settings_revision: 1,
            ..StorybookScreenState::default()
        };

        assert_eq!(
            ["action align", "event center", "state override"],
            status_labels(ScenarioContext::for_test("other", 0, &state))
        );
    }
}

#[path = "dedicated_dod_layout_align_center/align_child_width.rs"]
mod align_child_width;
pub(super) use align_child_width::align_center;
