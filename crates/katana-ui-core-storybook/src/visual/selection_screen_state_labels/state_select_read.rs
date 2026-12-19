use super::{
    COMBO_TWO_INDEX, DARK_OPTION_INDEX, LIGHT_OPTION_INDEX, SELECTION_LIST_MULTI_MASK,
    SELECTION_LIST_STATES, SYSTEM_OPTION_INDEX,
};

pub(in super::super) fn select_state(index: usize) -> &'static str {
    match index {
        LIGHT_OPTION_INDEX => "selected=light",
        DARK_OPTION_INDEX => "selected=dark",
        SYSTEM_OPTION_INDEX => "selected=system",
        _ => "selected=none",
    }
}

pub(in super::super) fn select_read_state(
    is_open: bool,
    selected_index: Option<usize>,
) -> &'static str {
    match (is_open, selected_index) {
        (true, Some(LIGHT_OPTION_INDEX)) => "open=true selected=light",
        (true, Some(DARK_OPTION_INDEX)) => "open=true selected=dark",
        (true, Some(SYSTEM_OPTION_INDEX)) => "open=true selected=system",
        (true, _) => "open=true selected=none",
        (false, Some(LIGHT_OPTION_INDEX)) => "open=false selected=light",
        (false, Some(DARK_OPTION_INDEX)) => "open=false selected=dark",
        (false, Some(SYSTEM_OPTION_INDEX)) => "open=false selected=system",
        (false, _) => "open=false selected=none",
    }
}

pub(in super::super) fn select_scroll_state(offset: usize) -> &'static str {
    match offset {
        0 => "scroll=0",
        1 => "scroll=1",
        2 => "scroll=2",
        _ => "scroll=3",
    }
}

pub(in super::super) fn combo_state(index: usize) -> &'static str {
    match index {
        COMBO_TWO_INDEX => "selected=two",
        _ => "selected=one",
    }
}

pub(in super::super) fn combo_read_state(
    is_open: bool,
    is_filtered: bool,
    selected_index: Option<usize>,
) -> &'static str {
    match (is_open, is_filtered, selected_index) {
        (true, true, Some(COMBO_TWO_INDEX)) => "open=true query=tw selected=two",
        (true, true, _) => "open=true query=tw selected=none",
        (false, false, Some(COMBO_TWO_INDEX)) => "open=false query=empty selected=two",
        (false, false, _) => "open=false query=empty selected=none",
        _ => "open=false query=empty selected=none",
    }
}

pub(in super::super) fn selection_list_state(
    single: Option<usize>,
    multi_mask: u8,
    focus: Option<usize>,
) -> &'static str {
    let target = (single, multi_mask & SELECTION_LIST_MULTI_MASK, focus);
    SELECTION_LIST_STATES
        .iter()
        .find_map(|(state, label)| (*state == target).then_some(*label))
        .unwrap_or("single=none multi=none focus=none")
}
