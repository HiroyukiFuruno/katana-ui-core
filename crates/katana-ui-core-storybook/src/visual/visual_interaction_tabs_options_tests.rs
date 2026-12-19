use super::visual_interaction_test_support::require_some;

use super::window_interaction::{StorybookWindowState, apply_click};

use super::{dedicated_tabs, layout_metrics, storybook_ui_option_contract};

use katana_ui_core::widget::molecules::{CloseableTabStripAction, MeasuredCloseableTab};

const PAGE: &str = "tabs";

const CORE_PLAN_WIDTH: u16 = 170;

const DEFAULT_OVERFLOW_TRIGGER_WIDTH: u16 = 44;

const EXPANDED_OVERFLOW_TRIGGER_WIDTH: u16 = 72;

const DEFAULT_GROUP_AUTO_EXPAND_MS: u16 = 500;

const EXPANDED_GROUP_AUTO_EXPAND_MS: u16 = 1000;

const EARLY_GROUP_EXPAND_MS: u16 = 999;

const MEASURED_README_WIDTH: u16 = 80;

const MEASURED_EDITOR_WIDTH: u16 = 60;

const MEASURED_PREVIEW_WIDTH: u16 = 40;

fn option_index(setting: &str) -> Result<usize, String> {
    storybook_ui_option_contract::options_for_page(PAGE)
        .iter()
        .position(|option| option.setting == setting)
        .ok_or_else(|| format!("missing tabs option `{setting}`"))
}

fn tab_ids(ids: &[katana_ui_core::widget::molecules::CloseableTabId]) -> Vec<&str> {
    ids.iter().map(|id| id.as_str()).collect()
}

fn expected_state_for_setting(setting: &str) -> Result<&'static str, String> {
    let state = match setting {
        "tabs.add" => "tabs.count=6 active=notes.md",
        "tabs.close" => "tabs.count=5 active=scratch.md",
        "tabs.pin" => "tabs.pinned=true left-fixed",
        "tabs.move" => "tabs.order=changed",
        "tabs.group" => "tabs.group=Docs",
        "tabs.overflow" => "tabs.overflow=menu",
        "tabs.active_scroll" => "tabs.active_scroll=follow",
        "tabs.icon" => "tabs.icon=svg",
        "tabs.dirty" => "tabs.dirty=true",
        "tabs.closeable" => "tabs.closeable=false",
        "tabs.tone" => "tabs.tone=warning",
        "tabs.tooltip" => "tabs.tooltip=visible",
        "tabs.accessibility_label" => "tabs.a11y=custom",
        "tabs.group_color" => "tabs.group_color=accent",
        "tabs.group_collapsed" => "tabs.group=collapsed",
        "tabs.overflow_width" => "tabs.overflow_width=72",
        "tabs.group_auto_expand" => "tabs.group_auto_expand=1000",
        _ => {
            return Err(format!(
                "missing state expectation for tabs option `{setting}`"
            ));
        }
    };
    Ok(state)
}

fn tab_order(state: &StorybookWindowState) -> Vec<&str> {
    dedicated_tabs::tab_ids_for_test(&state.screen_state.tabs)
}

#[path = "visual_interaction_tabs_options_tests/assert_tabs_state.rs"]
mod assert_tabs_state;
