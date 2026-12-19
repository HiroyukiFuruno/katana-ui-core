use super::super::{StoryCatalog, StoryExample};

mod accordion_story;

mod hover_card_story;

mod modal_story;

mod popover_story;

use katana_ui_core::component::ComponentAction;

use katana_ui_core::interaction::placement::Placement;

use katana_ui_core::interaction::{UiAction, UiCallbackLog};

use katana_ui_core::render_model::{UiDismissAction, UiNodeId, UiStateId, UiTone};

use katana_ui_core::{atom, layout, molecule};

const TOOLTIP_DELAY_MS: u16 = 240;

const TOOLTIP_MAX_WIDTH: u16 = 280;

const FIRST_OPTION_INDEX: usize = 0;

const SECOND_OPTION_INDEX: usize = 1;

const HOVER_CARD_OPEN_DELAY_MS: u16 = 100;

const HOVER_CARD_CLOSE_DELAY_MS: u16 = 50;

const ACCORDION_TREE_DEPTH: u8 = 2;

const POPOVER_OFFSET_X: i16 = 12;

const POPOVER_OFFSET_Y: i16 = 8;

fn notification_toast_story() -> StoryExample {
    let mut toast = molecule::NotificationToast::new("Notification")
        .open(true)
        .severity(UiTone::Warning)
        .timer_summary("duration=5000ms")
        .dismiss_action(UiDismissAction::Available)
        .child(atom::Badge::new("Info"))
        .child(atom::Text::new("Message"))
        .child(atom::Button::new("Undo"));
    let target = toast.state_id().clone();
    let result = toast.apply_action(&UiAction::dismiss(target));
    StoryCatalog::interactive_story("notification-toast", toast, result.callback_log)
}

fn segmented_toggle_story() -> StoryExample {
    let mut segmented = molecule::SegmentedToggle::new("Segmented toggle")
        .item(molecule::ChoiceItem::new("preview", "Preview"))
        .item(molecule::ChoiceItem::new("code", "Code"))
        .selected_index(1)
        .child(atom::Toggle::new("Preview"))
        .child(atom::Toggle::new("Code"));
    let target = segmented.state_id().clone();
    let result = segmented.apply_action(&UiAction::segmented_toggle_selected(target, 0));
    StoryCatalog::interactive_story("segmented-toggle", segmented, result.callback_log)
}

fn select_box_logs(select: &molecule::SelectBox) -> Vec<UiCallbackLog> {
    let target = select.state_id().clone();
    let mut logs = vec![UiCallbackLog::new(
        target.clone(),
        "select_state_read",
        "open=false selected=none",
        "open=false selected=none",
    )];
    logs.push(UiCallbackLog::new(
        target.clone(),
        "select_open",
        "open=false",
        "open=true",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "select_close",
        "open=true",
        "open=false",
    ));
    let mut log_select = select.clone();
    let result = log_select.apply_action(&UiAction::select_box_selected(
        target.clone(),
        SECOND_OPTION_INDEX,
    ));
    logs.extend(result.callback_log);
    logs.push(UiCallbackLog::new(
        target.clone(),
        "select_option",
        "selected=none",
        "selected=dark",
    ));
    logs.push(UiCallbackLog::new(
        target.clone(),
        "select_reset",
        "selected=dark",
        "selected=none",
    ));
    logs
}

fn select_box_harness(select: molecule::SelectBox) -> layout::Column {
    let target = select.state_id().clone();
    let typed: katana_ui_core::render_model::UiNode = select.clone().into();
    let typed_state = typed.props().interaction.summary();
    layout::Column::new()
        .child(select)
        .child(
            layout::Row::new()
                .child(atom::Button::new("state read"))
                .child(atom::Button::new("open"))
                .child(atom::Button::new("close"))
                .child(atom::Button::new("select dark"))
                .child(atom::Button::new("reset")),
        )
        .child(atom::Text::new(format!(
            "typed state: state_id={} {}",
            target.as_str(),
            typed_state
        )))
}

#[path = "molecule_interaction/box_story_combo.rs"]
mod box_story_combo;
pub(super) use box_story_combo::examples;
