use super::{
    CHIP_LABEL_COUNT, CLEAR_SIZE, CLEAR_X, CLEAR_Y, CONTROL_BUTTON_GAP, CONTROL_BUTTON_HEIGHT,
    CONTROL_BUTTON_WIDTH, CONTROL_BUTTON_X, CONTROL_BUTTON_Y, FIELD_HEIGHT, FIELD_TEXT_PADDING,
    FIELD_TEXT_X, FIELD_TEXT_X_WITH_LEADING_SLOT, FIELD_TRAILING_BUTTON_COUNT,
    FIELD_TRAILING_BUTTON_GAP, FIELD_TRAILING_BUTTON_INSET, FIELD_TRAILING_BUTTON_SIZE,
    FIELD_WIDTH, FIELD_X, FIELD_Y, LayoutRect, STATUS_GAP, STATUS_HEIGHT, STATUS_ROW_COUNT,
    STATUS_WIDTH, STATUS_X, STATUS_Y, TEXT_AREA_HEIGHT, TEXT_AREA_WIDTH, TEXT_AREA_Y, chip_rect,
};
#[cfg(test)]
use crate::visual::dedicated_dod_form_input_live_layout::TEXT_AREA_STATUS_WIDTH;
#[cfg(test)]
use crate::visual::dedicated_dod_form_input_live_layout::TEXT_AREA_STATUS_X;

pub(in super::super) fn search_state_read_button_rect(x: usize, y: usize) -> LayoutRect {
    LayoutRect::new(
        x + CONTROL_BUTTON_X,
        y + CONTROL_BUTTON_Y,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn text_input_field_rect(x: usize, y: usize) -> LayoutRect {
    LayoutRect::new(x + FIELD_X, y + FIELD_Y, FIELD_WIDTH, FIELD_HEIGHT)
}

pub(in super::super) fn search_field_rect(x: usize, y: usize) -> LayoutRect {
    text_input_field_rect(x, y)
}

pub(in super::super) fn text_input_text_x(x: usize, leading_slot_reserved: bool) -> usize {
    if leading_slot_reserved {
        return x + FIELD_TEXT_X_WITH_LEADING_SLOT;
    }
    x + FIELD_TEXT_X
}

pub(in super::super) fn text_input_text_clip_width(
    leading_slot_reserved: bool,
    trailing_icon_buttons: bool,
    clear_action: bool,
) -> usize {
    let text_x = if leading_slot_reserved {
        FIELD_TEXT_X_WITH_LEADING_SLOT
    } else {
        FIELD_TEXT_X
    };
    let trailing_width = if trailing_icon_buttons {
        FIELD_TRAILING_BUTTON_COUNT * FIELD_TRAILING_BUTTON_SIZE
            + (FIELD_TRAILING_BUTTON_COUNT - 1) * FIELD_TRAILING_BUTTON_GAP
            + FIELD_TRAILING_BUTTON_INSET
    } else if clear_action {
        FIELD_X + FIELD_WIDTH - CLEAR_X + FIELD_TEXT_PADDING
    } else {
        FIELD_TEXT_PADDING
    };
    FIELD_X
        .saturating_add(FIELD_WIDTH)
        .saturating_sub(text_x)
        .saturating_sub(trailing_width)
}

pub(in super::super) fn search_inline_clear_rect(x: usize, y: usize) -> LayoutRect {
    LayoutRect::new(x + CLEAR_X, y + CLEAR_Y, CLEAR_SIZE, CLEAR_SIZE)
}

pub(in super::super) fn search_type_query_button_rect(x: usize, y: usize) -> LayoutRect {
    let read = search_state_read_button_rect(x, y);
    LayoutRect::new(
        read.right() + CONTROL_BUTTON_GAP,
        read.y,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn search_submit_button_rect(x: usize, y: usize) -> LayoutRect {
    let read = search_state_read_button_rect(x, y);
    LayoutRect::new(
        read.x,
        read.bottom() + CONTROL_BUTTON_GAP,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn search_clear_button_rect(x: usize, y: usize) -> LayoutRect {
    let submit = search_submit_button_rect(x, y);
    LayoutRect::new(
        submit.right() + CONTROL_BUTTON_GAP,
        submit.y,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn search_case_toggle_button_rect(x: usize, y: usize) -> LayoutRect {
    let submit = search_submit_button_rect(x, y);
    LayoutRect::new(
        submit.x,
        submit.bottom() + CONTROL_BUTTON_GAP,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn search_regex_toggle_button_rect(x: usize, y: usize) -> LayoutRect {
    let case = search_case_toggle_button_rect(x, y);
    LayoutRect::new(
        case.right() + CONTROL_BUTTON_GAP,
        case.y,
        CONTROL_BUTTON_WIDTH,
        CONTROL_BUTTON_HEIGHT,
    )
}

pub(in super::super) fn text_input_status_rects(
    x: usize,
    y: usize,
) -> [LayoutRect; STATUS_ROW_COUNT] {
    [
        status_rect(x, y, 0),
        status_rect(x, y, 1),
        status_rect(x, y, 2),
    ]
}

pub(in super::super) fn text_input_chip_rects(
    x: usize,
    y: usize,
) -> [LayoutRect; CHIP_LABEL_COUNT] {
    [chip_rect(x, y, 0), chip_rect(x, y, 1), chip_rect(x, y, 2)]
}

pub(in super::super) fn text_area_rect(x: usize, y: usize) -> LayoutRect {
    LayoutRect::new(
        x + FIELD_X,
        y + TEXT_AREA_Y,
        TEXT_AREA_WIDTH,
        TEXT_AREA_HEIGHT,
    )
}

#[cfg(test)]
pub(in super::super) fn text_area_status_rects(
    x: usize,
    y: usize,
) -> [LayoutRect; STATUS_ROW_COUNT] {
    [
        text_area_status_rect(x, y, 0),
        text_area_status_rect(x, y, 1),
        text_area_status_rect(x, y, 2),
    ]
}

pub(super) fn status_rect(x: usize, y: usize, index: usize) -> LayoutRect {
    LayoutRect::new(
        x + STATUS_X,
        y + STATUS_Y + index * (STATUS_HEIGHT + STATUS_GAP),
        STATUS_WIDTH,
        STATUS_HEIGHT,
    )
}

#[cfg(test)]
pub(super) fn text_area_status_rect(x: usize, y: usize, index: usize) -> LayoutRect {
    LayoutRect::new(
        x + TEXT_AREA_STATUS_X,
        y + STATUS_Y + index * (STATUS_HEIGHT + STATUS_GAP),
        TEXT_AREA_STATUS_WIDTH,
        STATUS_HEIGHT,
    )
}
