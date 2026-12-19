use super::canvas::Canvas;

use super::dedicated_breadcrumb;

use super::dedicated_chip;

use super::dedicated_context_menu_popup;

use super::dedicated_dod_form_binary_choice_live;

use super::dedicated_dod_molecule_menu;

use super::dedicated_menu_button;

use super::dedicated_status_bar;

use super::dedicated_tabs_metrics::{STRIP_LEADING_INSET, STRIP_X, TAB_Y};

use super::dedicated_tooltip;

use super::preview_detail;

use super::runtime::StorybookKeyboardRuntimeReport;

use super::window_interaction::{
    StorybookWindowState, apply_clickable_keyboard_activation_for_audit,
    apply_clipboard_paste_text, apply_tabs_keyboard_shortcut, apply_text_area_key,
    apply_text_input_key, copy_selected_text_to_clipboard_for_frame, focus_clickable_at_for_audit,
    focus_tabs_at_for_audit,
};

use minifb::{Key, KeyRepeat, Window};

#[path = "window_keyboard_keymap.rs"]
mod keymap;

use keymap::{tabs_keyboard_shortcut, text_area_key, text_input_key};

const FOCUS_OFFSET: usize = 4;

pub(super) trait StorybookKeyboardInput {
    fn key_down(&self, key: Key) -> bool;
    fn keys_pressed(&self) -> Vec<Key>;
}

struct RuntimeKeyboardInput {
    pressed: Key,
}

fn focus_component_specific_clickable(state: &mut StorybookWindowState) -> Option<bool> {
    let target = preview_detail::component_action_hit_rect(state.selected_page);
    if matches!(state.selected_page, "checkbox" | "radio") {
        let row = dedicated_dod_form_binary_choice_live::row_rect(0, target.x, target.y);
        return Some(focus_clickable_at_for_audit(
            state,
            row.x + FOCUS_OFFSET,
            row.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "tooltip" {
        let anchor = dedicated_tooltip::anchor_hit_rect(state.preset_index);
        return Some(focus_clickable_at_for_audit(
            state,
            anchor.x + FOCUS_OFFSET,
            anchor.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "chip" {
        return Some(focus_clickable_at_for_audit(
            state,
            target.x + dedicated_chip::CHIP_X + FOCUS_OFFSET,
            target.y + dedicated_chip::CHIP_Y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "menu" {
        let row = dedicated_dod_molecule_menu::first_row_rect(target);
        return Some(focus_clickable_at_for_audit(
            state,
            row.x + FOCUS_OFFSET,
            row.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "context-menu" {
        let row = dedicated_context_menu_popup::insert_row_rect(target.x, target.y);
        return Some(focus_clickable_at_for_audit(
            state,
            row.x + FOCUS_OFFSET,
            row.y + FOCUS_OFFSET,
        ));
    }
    None
}

fn focus_navigation_clickable(state: &mut StorybookWindowState) -> Option<bool> {
    let target = preview_detail::component_action_hit_rect(state.selected_page);
    if state.selected_page == "breadcrumb" {
        let crumb = dedicated_breadcrumb::file_crumb_rect(target.x, target.y);
        return Some(focus_clickable_at_for_audit(
            state,
            crumb.x + FOCUS_OFFSET,
            crumb.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "menu-button" {
        let trigger = dedicated_menu_button::trigger_rect(target);
        return Some(focus_clickable_at_for_audit(
            state,
            trigger.x + FOCUS_OFFSET,
            trigger.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "status-bar"
        && let Some(segment) = dedicated_status_bar::segment_rect(0)
    {
        return Some(focus_clickable_at_for_audit(
            state,
            target.x + segment.x + FOCUS_OFFSET,
            target.y + segment.y + FOCUS_OFFSET,
        ));
    }
    if state.selected_page == "tabs" || state.selected_page == "closeable-tab-strip" {
        let x = target.x + STRIP_X + STRIP_LEADING_INSET + FOCUS_OFFSET;
        let y = target.y + TAB_Y + FOCUS_OFFSET;
        return Some(focus_tabs_at_for_audit(state, x, y));
    }
    None
}

#[cfg(all(not(test), target_os = "macos"))]
fn read_clipboard_text() -> Option<String> {
    match crate::system::ProcessCommand::read_stdout("pbpaste") {
        Ok(text) => Some(text),
        Err(error) => {
            eprintln!("[katana-ui-core-storybook] clipboard read failed: {error}");
            None
        }
    }
}

#[cfg(any(test, not(target_os = "macos")))]
fn read_clipboard_text() -> Option<String> {
    None
}

#[cfg(test)]
#[path = "window_keyboard/tests.rs"]
mod tests;

#[path = "window_keyboard/keyboard_apply_key.rs"]
mod keyboard_apply_key;
pub(super) use keyboard_apply_key::{apply_keyboard, runtime_report};

#[cfg(test)]
use keyboard_apply_key::{
    apply_keyboard_key, apply_keyboard_key_with_clipboard, focus_default_clickable,
};
