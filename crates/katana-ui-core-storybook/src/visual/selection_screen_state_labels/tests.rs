const SCROLL_STEPS: usize = 3;
const BITMASK_SINGLE: u8 = 0b0010;
const BITMASK_DOUBLE: u8 = 0b0110;
const LAST_OPTION_INDEX: usize = 9;
const LAST_OPTION_MASK: u8 = 0b1001;
use super::*;

#[test]
fn selection_labels_cover_every_declared_state() {
    assert_select_labels();
    assert_combo_labels();
    assert_selection_list_labels();
}

fn assert_select_labels() {
    for index in [
        0,
        LIGHT_OPTION_INDEX,
        DARK_OPTION_INDEX,
        SYSTEM_OPTION_INDEX,
    ] {
        assert!(!select_state(index).is_empty());
    }
    for open in [false, true] {
        for selected in [
            None,
            Some(LIGHT_OPTION_INDEX),
            Some(DARK_OPTION_INDEX),
            Some(SYSTEM_OPTION_INDEX),
        ] {
            assert!(!select_read_state(open, selected).is_empty());
        }
    }
    for offset in 0..=SCROLL_STEPS {
        assert!(!select_scroll_state(offset).is_empty());
    }
}

fn assert_combo_labels() {
    for index in [0, COMBO_TWO_INDEX] {
        assert!(!combo_state(index).is_empty());
    }
    for state in [
        (true, true, Some(COMBO_TWO_INDEX)),
        (true, true, None),
        (false, false, Some(COMBO_TWO_INDEX)),
        (false, false, None),
        (true, false, Some(COMBO_TWO_INDEX)),
    ] {
        assert!(!combo_read_state(state.0, state.1, state.2).is_empty());
    }
}

fn assert_selection_list_labels() {
    assert_selection_list_primary_states();
    assert_selection_list_masked_states();
}

fn assert_selection_list_primary_states() {
    assert_selection_list_unmasked_states();
    assert_selection_list_single_mask_states();
}

fn assert_selection_list_unmasked_states() {
    for state in [
        (None, 0, None),
        (None, 0, Some(0)),
        (Some(0), 0, Some(0)),
        (Some(LIGHT_OPTION_INDEX), 0, Some(LIGHT_OPTION_INDEX)),
        (Some(DARK_OPTION_INDEX), 0, Some(DARK_OPTION_INDEX)),
        (Some(SYSTEM_OPTION_INDEX), 0, Some(SYSTEM_OPTION_INDEX)),
        (
            Some(LIGHT_OPTION_INDEX),
            BITMASK_SINGLE,
            Some(LIGHT_OPTION_INDEX),
        ),
        (
            Some(LIGHT_OPTION_INDEX),
            BITMASK_DOUBLE,
            Some(DARK_OPTION_INDEX),
        ),
        (
            Some(DARK_OPTION_INDEX),
            BITMASK_DOUBLE,
            Some(DARK_OPTION_INDEX),
        ),
        (
            Some(DARK_OPTION_INDEX),
            BITMASK_DOUBLE,
            Some(SYSTEM_OPTION_INDEX),
        ),
        (
            Some(SYSTEM_OPTION_INDEX),
            BITMASK_DOUBLE,
            Some(SYSTEM_OPTION_INDEX),
        ),
        (Some(SYSTEM_OPTION_INDEX), BITMASK_DOUBLE, Some(0)),
        (Some(0), BITMASK_DOUBLE, Some(0)),
    ] {
        assert!(!selection_list_state(state.0, state.1, state.2).is_empty());
    }
}

fn assert_selection_list_single_mask_states() {
    for state in [
        (
            Some(DARK_OPTION_INDEX),
            BITMASK_SINGLE,
            Some(DARK_OPTION_INDEX),
        ),
        (
            Some(SYSTEM_OPTION_INDEX),
            BITMASK_SINGLE,
            Some(SYSTEM_OPTION_INDEX),
        ),
        (Some(0), BITMASK_SINGLE, Some(0)),
    ] {
        assert!(!selection_list_state(state.0, state.1, state.2).is_empty());
    }
}

fn assert_selection_list_masked_states() {
    for state in [
        (
            Some(SYSTEM_OPTION_INDEX),
            BITMASK_SINGLE,
            Some(SYSTEM_OPTION_INDEX),
        ),
        (Some(0), BITMASK_SINGLE, Some(0)),
        (
            Some(LAST_OPTION_INDEX),
            BITMASK_SINGLE | BITMASK_DOUBLE | LAST_OPTION_MASK,
            Some(LAST_OPTION_INDEX),
        ),
    ] {
        assert!(!selection_list_state(state.0, state.1, state.2).is_empty());
    }
}
