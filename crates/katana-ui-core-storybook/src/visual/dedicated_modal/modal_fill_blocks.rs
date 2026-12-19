use super::{
    BACKDROP_HEIGHT, BACKDROP_WIDTH, BACKDROP_X, BACKDROP_Y, BLOCK_COUNT, Block, CLOSE_HEIGHT,
    CLOSE_WIDTH, CLOSE_X, CLOSE_Y, Canvas, DIALOG_HEIGHT, DIALOG_WIDTH, DIALOG_X, DIALOG_Y,
    ESCAPE_PRESET_INDEX, FOCUS_PRESET_INDEX, NATIVE_HEIGHT, NATIVE_WIDTH, NATIVE_X, NATIVE_Y,
    PARENT_BLOCK_PRESET_INDEX, Rect, ScenarioContext, TITLE_SIZE_PRESET_INDEX, TextRenderer,
    VisualPalette, common, dedicated_modal_labels, m,
};
#[cfg(test)]
use crate::visual::dedicated_modal::MODAL_BLOCK_COUNT;
#[cfg(test)]
use crate::visual::dedicated_modal::ModalBlockSnapshot;

pub(in super::super) fn modal(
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
        "Modal / Overlay",
        &blocks(palette, scenario),
        &dedicated_modal_labels::labels(palette, scenario),
    );
}

pub(super) fn blocks(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [Block; BLOCK_COUNT] {
    [
        Block::new(
            BACKDROP_X,
            BACKDROP_Y,
            modal_surface_width(scenario, BACKDROP_WIDTH),
            modal_surface_height(scenario, BACKDROP_HEIGHT),
            backdrop_fill(scenario),
        ),
        Block::outlined(
            DIALOG_X,
            DIALOG_Y,
            modal_surface_width(scenario, dialog_width(scenario)),
            modal_surface_height(scenario, DIALOG_HEIGHT),
            dialog_fill(palette, scenario),
        ),
        Block::outlined(
            NATIVE_X,
            NATIVE_Y,
            modal_surface_width(scenario, NATIVE_WIDTH),
            modal_surface_height(scenario, NATIVE_HEIGHT),
            native_fill(palette, scenario),
        ),
        Block::outlined(
            CLOSE_X,
            CLOSE_Y,
            modal_surface_width(scenario, CLOSE_WIDTH),
            modal_surface_height(scenario, CLOSE_HEIGHT),
            close_fill(palette, scenario),
        ),
    ]
}

#[cfg(test)]
pub(in super::super) fn modal_blocks_for_test(
    palette: &VisualPalette,
    scenario: ScenarioContext<'_>,
) -> [ModalBlockSnapshot; MODAL_BLOCK_COUNT] {
    [
        ModalBlockSnapshot {
            rect: Rect::new(
                BACKDROP_X,
                BACKDROP_Y,
                modal_surface_width(scenario, BACKDROP_WIDTH),
                modal_surface_height(scenario, BACKDROP_HEIGHT),
            ),
            fill: backdrop_fill(scenario),
        },
        ModalBlockSnapshot {
            rect: Rect::new(
                DIALOG_X,
                DIALOG_Y,
                modal_surface_width(scenario, dialog_width(scenario)),
                modal_surface_height(scenario, DIALOG_HEIGHT),
            ),
            fill: dialog_fill(palette, scenario),
        },
        ModalBlockSnapshot {
            rect: Rect::new(
                NATIVE_X,
                NATIVE_Y,
                modal_surface_width(scenario, NATIVE_WIDTH),
                modal_surface_height(scenario, NATIVE_HEIGHT),
            ),
            fill: native_fill(palette, scenario),
        },
        ModalBlockSnapshot {
            rect: Rect::new(
                CLOSE_X,
                CLOSE_Y,
                modal_surface_width(scenario, CLOSE_WIDTH),
                modal_surface_height(scenario, CLOSE_HEIGHT),
            ),
            fill: close_fill(palette, scenario),
        },
    ]
}

pub(super) fn modal_surface_width(scenario: ScenarioContext<'_>, width: usize) -> usize {
    if scenario.selected_page == "modal" && !scenario.screen_state.modal_open {
        return m::PX_0;
    }
    width
}

pub(super) fn modal_surface_height(scenario: ScenarioContext<'_>, height: usize) -> usize {
    if scenario.selected_page == "modal" && !scenario.screen_state.modal_open {
        return m::PX_0;
    }
    height
}

pub(super) fn backdrop_fill(scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == PARENT_BLOCK_PRESET_INDEX {
        return common::PURPLE;
    }
    m::COLOR_MODAL_BACKDROP
}

pub(super) fn dialog_width(scenario: ScenarioContext<'_>) -> usize {
    if scenario.preset_index == TITLE_SIZE_PRESET_INDEX {
        return NATIVE_WIDTH;
    }
    DIALOG_WIDTH
}

pub(super) fn dialog_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.screen_state.has_settings_override() {
        return common::WARN;
    }
    if scenario.screen_state.has_widget_action() {
        return palette.accent;
    }
    if scenario.preset_index == ESCAPE_PRESET_INDEX {
        return palette.panel;
    }
    palette.surface
}

pub(super) fn native_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == FOCUS_PRESET_INDEX {
        return palette.accent;
    }
    palette.panel
}

pub(super) fn close_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == ESCAPE_PRESET_INDEX {
        return common::DANGER;
    }
    palette.accent
}
