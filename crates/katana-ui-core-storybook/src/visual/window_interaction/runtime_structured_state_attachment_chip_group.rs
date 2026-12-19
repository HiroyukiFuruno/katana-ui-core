use super::{
    AttachmentChipRuntimeState, CHIP_GROUP_AVAILABLE_WIDTH, CHIP_GROUP_CHIP_WIDTH, CHIP_GROUP_GAP,
    CHIP_GROUP_OVERFLOW_TRIGGER_WIDTH, ChipGroupRuntimeState, RuntimeStructuredUpdate,
};

const fn chip_group_dismiss_label(dismissed: bool) -> &'static str {
    if dismissed {
        "dismissed=focused"
    } else {
        "dismissed=ignored"
    }
}

fn chip_group_overflow_open_event() -> bool {
    use katana_ui_core::atom::Chip;
    use katana_ui_core::molecule::{ChipGroup, ChipGroupAction, ChipGroupEvent, ChipGroupOverflow};

    let second = Chip::new("second");
    let third = Chip::new("third");
    let second_id = second.state_id().clone();
    let third_id = third.state_id().clone();
    let mut group = ChipGroup::new("filters")
        .chip(Chip::new("first"), CHIP_GROUP_CHIP_WIDTH)
        .chip(second, CHIP_GROUP_CHIP_WIDTH)
        .chip(third, CHIP_GROUP_CHIP_WIDTH)
        .gap(CHIP_GROUP_GAP)
        .available_width(CHIP_GROUP_AVAILABLE_WIDTH)
        .overflow_trigger_width(CHIP_GROUP_OVERFLOW_TRIGGER_WIDTH)
        .wrap(false)
        .overflow(ChipGroupOverflow::Menu);
    let events = group.apply_action(ChipGroupAction::OpenOverflow);
    group.overflow_open()
        && events
            == [ChipGroupEvent::OverflowOpened {
                hidden_chip_ids: vec![second_id, third_id],
            }]
}

fn chip_group_keyboard_dismiss_event() -> bool {
    use katana_ui_core::atom::{Chip, ChipKeyboardInput};
    use katana_ui_core::molecule::{ChipGroup, ChipGroupEvent, ChipGroupFocusTarget};

    let first = Chip::new("first");
    let first_id = first.state_id().clone();
    let second = Chip::new("second").dismissible(true).focused(true);
    let second_id = second.state_id().clone();
    let mut group = ChipGroup::new("filters")
        .chip(first, CHIP_GROUP_CHIP_WIDTH)
        .chip(second, CHIP_GROUP_CHIP_WIDTH);
    let events = group.dismiss_focused_with_keyboard(ChipKeyboardInput::Backspace);
    events
        == [ChipGroupEvent::ChipDismissed {
            chip_id: second_id,
            focus_target: ChipGroupFocusTarget::Chip(first_id),
        }]
}

#[cfg(test)]
#[path = "runtime_structured_state_attachment_chip_group/tests.rs"]
mod tests;

#[path = "runtime_structured_state_attachment_chip_group/attachment_chip_label.rs"]
mod attachment_chip_label;

#[cfg(test)]
use attachment_chip_label::{
    attachment_retry_label, attachment_status_label, chip_group_overflow_label,
};
