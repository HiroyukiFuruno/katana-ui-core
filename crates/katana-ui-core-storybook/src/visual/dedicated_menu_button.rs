use super::canvas::Canvas;

use super::dedicated_dod_common::{self as common, Block, Rect, TextSpec};

use super::dedicated_dod_metrics as m;

use super::layout_metrics::LayoutRect;

use super::palette::VisualPalette;

use super::render_context::ScenarioContext;

use super::text::TextRenderer;

const TRIGGER_X: usize = 34;

const TRIGGER_Y: usize = 34;

const TRIGGER_WIDTH: usize = 154;

const TRIGGER_HEIGHT: usize = 26;

const STRIPE_WIDTH: usize = 5;

const MENU_X: usize = 34;

const MENU_Y: usize = 70;

const MENU_WIDTH: usize = 198;

const MENU_HEIGHT: usize = 50;

const ITEM_X: usize = MENU_X + 8;

const FIRST_ITEM_Y: usize = MENU_Y + 7;

const SECOND_ITEM_Y: usize = MENU_Y + 28;

const ITEM_WIDTH: usize = MENU_WIDTH - 16;

const ITEM_HEIGHT: usize = 16;

const LABEL_X_OFFSET: usize = 10;

const LABEL_Y_OFFSET: usize = 8;

const ITEM_LABEL_X_OFFSET: usize = 8;

const ITEM_LABEL_Y_OFFSET: usize = 5;

const BLOCK_COUNT: usize = 5;

const LABEL_COUNT: usize = 3;

const OPEN_PRESET_INDEX: usize = 1;

const DISABLED_PRESET_INDEX: usize = 2;

const THEME_PRESET_INDEX: usize = 3;

fn second_item_fill(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.panel;
    }
    if is_open(scenario) || scenario.preset_index == THEME_PRESET_INDEX {
        return palette.surface;
    }
    menu_fill(palette, scenario)
}

fn first_item_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if is_open(scenario) {
        return palette.background;
    }
    palette.text
}

fn second_item_text(palette: &VisualPalette, scenario: ScenarioContext<'_>) -> u32 {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return palette.muted;
    }
    palette.text
}

fn trigger_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return "Actions disabled";
    }
    if is_open(scenario) {
        return "Actions open";
    }
    "Actions"
}

fn first_item_label(scenario: ScenarioContext<'_>) -> &'static str {
    if is_open(scenario) {
        return "New file";
    }
    "Closed"
}

fn second_item_label(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.preset_index == DISABLED_PRESET_INDEX {
        return "Unavailable";
    }
    "Rename"
}

fn is_open(scenario: ScenarioContext<'_>) -> bool {
    scenario.preset_index == OPEN_PRESET_INDEX || scenario.screen_state.selection.select_open
}

pub(super) fn trigger_rect(component: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        component.x + TRIGGER_X,
        component.y + TRIGGER_Y,
        TRIGGER_WIDTH,
        TRIGGER_HEIGHT,
    )
}

pub(super) fn first_item_rect(component: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        component.x + ITEM_X,
        component.y + FIRST_ITEM_Y,
        ITEM_WIDTH,
        ITEM_HEIGHT,
    )
}

pub(super) fn second_item_rect(component: LayoutRect) -> LayoutRect {
    LayoutRect::new(
        component.x + ITEM_X,
        component.y + SECOND_ITEM_Y,
        ITEM_WIDTH,
        ITEM_HEIGHT,
    )
}

#[path = "dedicated_menu_button/fill_trigger_menu.rs"]
mod fill_trigger_menu;
pub(super) use fill_trigger_menu::menu_button;
use fill_trigger_menu::menu_fill;
