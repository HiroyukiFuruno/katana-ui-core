const LIGHT_OPTION_INDEX: usize = 1;

const DARK_OPTION_INDEX: usize = 2;

const SYSTEM_OPTION_INDEX: usize = 3;

const COMBO_TWO_INDEX: usize = 1;

const SELECTION_LIST_ZERO_INDEX: usize = 0;

const SELECTION_LIST_ONE_INDEX: usize = 1;

const SELECTION_LIST_TWO_INDEX: usize = 2;

const SELECTION_LIST_THREE_INDEX: usize = 3;

const SELECTION_LIST_MULTI_MASK: u8 = 0b1111;

const SELECTION_LIST_SECOND_MASK: u8 = 0b0010;

const SELECTION_LIST_SECOND_THIRD_MASK: u8 = 0b0110;

type SelectionListState = (Option<usize>, u8, Option<usize>);

const SELECTION_LIST_STATES: [(SelectionListState, &str); 16] = [
    ((None, 0, None), "single=none multi=none focus=none"),
    (
        (None, 0, Some(SELECTION_LIST_ZERO_INDEX)),
        "single=none multi=none focus=0",
    ),
    (
        (
            Some(SELECTION_LIST_ZERO_INDEX),
            0,
            Some(SELECTION_LIST_ZERO_INDEX),
        ),
        "single=0 multi=none focus=0",
    ),
    (
        (
            Some(SELECTION_LIST_ONE_INDEX),
            0,
            Some(SELECTION_LIST_ONE_INDEX),
        ),
        "single=1 multi=none focus=1",
    ),
    (
        (
            Some(SELECTION_LIST_TWO_INDEX),
            0,
            Some(SELECTION_LIST_TWO_INDEX),
        ),
        "single=2 multi=none focus=2",
    ),
    (
        (
            Some(SELECTION_LIST_THREE_INDEX),
            0,
            Some(SELECTION_LIST_THREE_INDEX),
        ),
        "single=3 multi=none focus=3",
    ),
    (
        (
            Some(SELECTION_LIST_ONE_INDEX),
            SELECTION_LIST_SECOND_MASK,
            Some(SELECTION_LIST_ONE_INDEX),
        ),
        "single=1 multi=1 focus=1",
    ),
    (
        (
            Some(SELECTION_LIST_ONE_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_TWO_INDEX),
        ),
        "single=1 multi=1,2 focus=2",
    ),
    (
        (
            Some(SELECTION_LIST_TWO_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_TWO_INDEX),
        ),
        "single=2 multi=1,2 focus=2",
    ),
    (
        (
            Some(SELECTION_LIST_TWO_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_THREE_INDEX),
        ),
        "single=2 multi=1,2 focus=3",
    ),
    (
        (
            Some(SELECTION_LIST_THREE_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_THREE_INDEX),
        ),
        "single=3 multi=1,2 focus=3",
    ),
    (
        (
            Some(SELECTION_LIST_THREE_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_ZERO_INDEX),
        ),
        "single=3 multi=1,2 focus=0",
    ),
    (
        (
            Some(SELECTION_LIST_ZERO_INDEX),
            SELECTION_LIST_SECOND_THIRD_MASK,
            Some(SELECTION_LIST_ZERO_INDEX),
        ),
        "single=0 multi=1,2 focus=0",
    ),
    (
        (
            Some(SELECTION_LIST_TWO_INDEX),
            SELECTION_LIST_SECOND_MASK,
            Some(SELECTION_LIST_TWO_INDEX),
        ),
        "single=2 multi=1 focus=2",
    ),
    (
        (
            Some(SELECTION_LIST_THREE_INDEX),
            SELECTION_LIST_SECOND_MASK,
            Some(SELECTION_LIST_THREE_INDEX),
        ),
        "single=3 multi=1 focus=3",
    ),
    (
        (
            Some(SELECTION_LIST_ZERO_INDEX),
            SELECTION_LIST_SECOND_MASK,
            Some(SELECTION_LIST_ZERO_INDEX),
        ),
        "single=0 multi=1 focus=0",
    ),
];

#[cfg(test)]
#[path = "selection_screen_state_labels/tests.rs"]
mod tests;

#[path = "selection_screen_state_labels/state_select_read.rs"]
mod state_select_read;
pub(super) use state_select_read::{
    combo_read_state, combo_state, select_read_state, select_scroll_state, select_state,
    selection_list_state,
};
