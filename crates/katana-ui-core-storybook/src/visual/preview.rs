use super::canvas::Canvas;

use super::layout_metrics::{LayoutRect, PREVIEW_X};

use super::preset_tabs;

use super::preview_detail;

use super::render_context::{RenderContext, ScenarioContext};

use super::text::TextVerticalBox;

use crate::catalog::StoryPresetLabels;

use katana_ui_core::render_model::{UiNode, UiNodeKind};

const PREVIEW_TITLE_Y: usize = 24;

const PREVIEW_META_Y: usize = 54;

const SUMMARY_Y: usize = 72;

const PREVIEW_TITLE_SIZE: f32 = 22.0;

const PREVIEW_META_SIZE: f32 = 13.0;

const SUMMARY_HEIGHT: usize = 24;

const SUMMARY_WIDTH: usize = 168;

const SUMMARY_GAP: usize = 10;

const SUMMARY_PADDING_X: usize = 8;

const SUMMARY_SIZE: f32 = 10.0;

const SUMMARY_COUNT: usize = 4;

const SUMMARY_TOOLTIP_Y_GAP: usize = 6;

const SUMMARY_TOOLTIP_HEIGHT: usize = 28;

const SUMMARY_TOOLTIP_PADDING_X: usize = 10;

const SUMMARY_TOOLTIP_MIN_WIDTH: usize = 160;

const SUMMARY_TOOLTIP_MAX_WIDTH: usize = 360;

const SUMMARY_TOOLTIP_CHAR_WIDTH: usize = 8;

struct SummarySample {
    full: String,
    visible: String,
}

fn preview_meta(scenario: ScenarioContext<'_>) -> &'static str {
    if scenario.screen_state.action_count > 0 || scenario.screen_state.last_action != "none" {
        return "operation after / callback log visible";
    }
    if scenario.preset_index > 0 {
        return "preset state / public API visible";
    }
    "core-only / pure Rust / late-bound style"
}

fn short_value(value: &str) -> String {
    const MAX_CHARS: usize = 20;
    const SUFFIX: &str = "...";
    if value.chars().count() <= MAX_CHARS {
        return value.to_string();
    }
    let keep = MAX_CHARS - SUFFIX.len();
    let prefix: String = value.chars().take(keep).collect();
    format!("{prefix}{SUFFIX}")
}

fn preset_label(scenario: ScenarioContext<'_>) -> &'static str {
    let labels = StoryPresetLabels::for_page(scenario.selected_page);
    labels
        .get(scenario.preset_index)
        .copied()
        .unwrap_or(labels[0])
}

fn is_button_page(page: &str) -> bool {
    matches!(
        page,
        "button" | "text-button" | "svg-button" | "icon-text-button"
    )
}

pub(super) fn summary_control_index_at(x: usize, y: usize) -> Option<usize> {
    (0..SUMMARY_COUNT).find(|index| summary_control_rect(*index).contains(x, y))
}

fn summary_control_rect(index: usize) -> LayoutRect {
    LayoutRect::new(
        PREVIEW_X + index * (SUMMARY_WIDTH + SUMMARY_GAP),
        SUMMARY_Y,
        SUMMARY_WIDTH,
        SUMMARY_HEIGHT,
    )
}

#[cfg(test)]
pub(super) const fn summary_controls_right_edge() -> usize {
    PREVIEW_X + SUMMARY_COUNT * SUMMARY_WIDTH + (SUMMARY_COUNT - 1) * SUMMARY_GAP
}

#[cfg(test)]
pub(super) const fn summary_control_height() -> usize {
    SUMMARY_HEIGHT
}

#[cfg(test)]
pub(super) fn summary_control_rect_for_test(index: usize) -> LayoutRect {
    summary_control_rect(index)
}

fn panel_child<'a>(root: &'a UiNode, label: &str) -> Option<&'a UiNode> {
    root.children()
        .iter()
        .find(|it| it.kind() == UiNodeKind::Panel && it.props().label == label)
}

#[path = "preview/summary_draw_samples.rs"]
mod summary_draw_samples;
pub(super) use summary_draw_samples::{draw, draw_overlay};
#[cfg(test)]
pub(super) use summary_draw_samples::{
    summary_full_samples_for_test, summary_visible_samples_for_test,
};
