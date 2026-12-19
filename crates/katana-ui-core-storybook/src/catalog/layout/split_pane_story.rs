use super::super::{StoryCatalog, StoryExample};

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::{UiAction, UiCallbackLog};

use katana_ui_core::layout::SplitPaneResizeSource;

use katana_ui_core::render_model::UiStateId;

use katana_ui_core::{atom, layout};

const MIN_PERCENT: u8 = 20;

const MAX_PERCENT: u8 = 80;

const RESET_PERCENT: u8 = 50;

const RESIZE_PERCENT: u8 = 64;

const KEYBOARD_PERCENT: u8 = 56;

const CLAMP_INPUT_PERCENT: u8 = 8;

const HANDLE_WIDTH_PX: u8 = 8;

const KEYBOARD_DELTA: i8 = 4;

const DISABLED_POINTER_DELTA: i8 = 8;

fn clamped_resize_logs(split: &mut layout::SplitPane, target: UiStateId) -> Vec<UiCallbackLog> {
    let mut logs = split
        .apply_action(&UiAction::split_pane_resized(
            target.clone(),
            CLAMP_INPUT_PERCENT,
        ))
        .callback_log;
    logs.push(log(
        target,
        "split_pane_clamped",
        "requested=8 min=20 max=80",
        "ratio=20 clamped=true",
    ));
    logs
}

fn resize_action_logs(split: &mut layout::SplitPane, target: UiStateId) -> Vec<UiCallbackLog> {
    let mut logs = Vec::new();
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_resized(
                target.clone(),
                RESIZE_PERCENT,
            ))
            .callback_log,
    );
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_keyboard_resize(
                target.clone(),
                KEYBOARD_PERCENT,
            ))
            .callback_log,
    );
    logs.extend(
        split
            .apply_action(&UiAction::split_pane_reset(target))
            .callback_log,
    );
    logs
}

fn disabled_resize_logs() -> Vec<UiCallbackLog> {
    let mut disabled = layout::SplitPane::new().resize_mode(layout::SplitPaneResizeMode::Disabled);
    disabled
        .apply_action(&UiAction::split_pane_resize_by(
            disabled.state_id().clone(),
            DISABLED_POINTER_DELTA,
            SplitPaneResizeSource::Pointer,
        ))
        .callback_log
}

#[path = "split_pane_story/pane_split_preview.rs"]
mod pane_split_preview;
use pane_split_preview::log;
pub(super) use pane_split_preview::story;
