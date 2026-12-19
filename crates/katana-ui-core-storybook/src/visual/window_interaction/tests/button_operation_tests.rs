use super::super::button_operation::{StorybookButtonOperation, button_operation_at};

use super::super::{StorybookWindowState, apply_click, cursor_style_at_for_test};

use crate::visual::button_options::{StorybookButtonOptionControl, control_rect};

use crate::visual::navigation_tree::{NavigationRow, row_from_click};

use crate::visual::window_interaction::StorybookCursorStyle;

use crate::visual::{layout_metrics, preview_detail, render};

const UI_INTERACTION_DIFF_THRESHOLD: usize = 500;

const BUTTON_BODY_DIFF_THRESHOLD: usize = 40;

const TEXT_BUTTON_PAGE: &str = "text-button";

const BUTTON_VARIANT_PAGES: &[(&str, &str, &str)] = &[
    ("button", "button_press", "button_clicked"),
    ("text-button", "text_button_press", "text_button_clicked"),
    ("svg-button", "svg_button_press", "svg_button_clicked"),
    (
        "icon-text-button",
        "icon_text_button_press",
        "icon_text_button_clicked",
    ),
];

const BUTTON_FAMILY_CURSOR_PAGES: &[&str] = &[
    "button",
    "text-button",
    "svg-button",
    "icon-text-button",
    "menu-button",
];

#[path = "button_operation_tests/button_action_event.rs"]
mod button_action_event;
use button_action_event::{
    assert_button_option_control_updates_action_event_state_option_and_rendering, click_page,
};

#[path = "button_operation_tests/button_state_click.rs"]
mod button_state_click;
use button_state_click::{button_state, pixel_diff};
