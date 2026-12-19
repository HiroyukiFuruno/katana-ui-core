use super::button_options::{
    CONTROL_COUNT, FIRST_ROW_Y_OFFSET, ROW_GAP, ROW_HEIGHT, ROW_WIDTH, ROW_X, SECTION_WIDTH,
    SECTION_X, StorybookButtonHeightMode, StorybookButtonOptionControl, StorybookButtonOptions,
    StorybookButtonWidthMode, control_index,
};

use super::canvas::Canvas;

use super::dedicated_dod_atom_button_live::ButtonLiveKind;

use super::dedicated_dod_atom_button_live_surface::{button_layout, measure_button_label_width};

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::switch_control;

use super::text::{TextRenderer, TextVerticalBox};

const SECTION_HEADER_HEIGHT: usize = 38;

const SECTION_ACCENT_WIDTH: usize = 4;

const SECTION_TITLE_X_OFFSET: usize = 10;

const SECTION_TITLE_Y_OFFSET: usize = 12;

const LABEL_X_OFFSET: usize = 8;

const LABEL_SIZE: f32 = 10.5;

const CONTROL_WIDTH: usize = 106;

const CONTROL_HEIGHT: usize = 22;

const CONTROL_X_OFFSET: usize = ROW_WIDTH - CONTROL_WIDTH - 8;

const CONTROL_Y_OFFSET: usize = 4;

const TOGGLE_WIDTH: usize = 48;

const TOGGLE_HEIGHT: usize = 22;

const TOGGLE_X_OFFSET: usize = ROW_WIDTH - TOGGLE_WIDTH - 12;

const TOGGLE_Y_OFFSET: usize = 4;

const TEXT_X_OFFSET: usize = 10;

const TEXT_SIZE: f32 = 10.0;

const WIDTH_VALUE_SUFFIX: &str = "px";

const HEIGHT_VALUE_SUFFIX: &str = "px";

fn effective_width(text: &TextRenderer, scenario: ScenarioContext<'_>) -> usize {
    effective_layout_dimension(text, scenario).0
}

fn effective_height(scenario: ScenarioContext<'_>) -> usize {
    let kind = button_kind_for_page(scenario.selected_page);
    let layout = button_layout(
        scenario
            .screen_state
            .button_options
            .effective_preset_index(scenario.preset_index),
        scenario.screen_state.button_options.width_mode,
        scenario.screen_state.button_options.height_mode,
        0,
        kind.has_icon(),
        kind.has_visible_label(),
    );
    layout.height
}

fn effective_layout_dimension(
    text: &TextRenderer,
    scenario: ScenarioContext<'_>,
) -> (usize, usize) {
    let kind = button_kind_for_page(scenario.selected_page);
    let label_width = measure_button_label_width(text, button_label_for_kind(kind));
    let layout = button_layout(
        scenario
            .screen_state
            .button_options
            .effective_preset_index(scenario.preset_index),
        scenario.screen_state.button_options.width_mode,
        scenario.screen_state.button_options.height_mode,
        label_width,
        kind.has_icon(),
        kind.has_visible_label(),
    );
    (layout.width, layout.height)
}

fn button_kind_for_page(page: &str) -> ButtonLiveKind {
    match page {
        "text-button" => ButtonLiveKind::TextButton,
        "svg-button" => ButtonLiveKind::SvgButton,
        "icon-text-button" => ButtonLiveKind::IconTextButton,
        _ => ButtonLiveKind::Button,
    }
}

const fn button_label_for_kind(kind: ButtonLiveKind) -> &'static str {
    match kind {
        ButtonLiveKind::Button => "Save changes",
        ButtonLiveKind::TextButton => "Text action",
        ButtonLiveKind::SvgButton => "Svg action",
        ButtonLiveKind::IconTextButton => "Open folder",
    }
}

#[cfg(test)]
pub(super) fn effective_setting_value_for_test(
    scenario: ScenarioContext<'_>,
    control: StorybookButtonOptionControl,
) -> String {
    let facade =
        katana_ui_core::facade::UiCoreFacade::new(katana_ui_core::theme::ThemeSnapshot::dark());
    let text = TextRenderer::load(&facade, facade.default_font_role());
    effective_setting_value(&text, scenario, control)
}

#[cfg(test)]
#[path = "button_options_draw/tests.rs"]
mod tests;

#[path = "button_options_draw/draw_value.rs"]
mod draw_value;
pub(super) use draw_value::draw_controls;

#[cfg(test)]
use draw_value::{draw_toggle, effective_setting_value};
