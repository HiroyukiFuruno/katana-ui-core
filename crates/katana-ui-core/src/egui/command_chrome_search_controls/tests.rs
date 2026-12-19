use super::rows_for_layout;

const GAP: f32 = 6.0;
const INPUT_WIDTH: f32 = 190.0;
const CONTROL_WIDTH: f32 = 100.0;

#[test]
fn wide_search_without_replace_stays_on_one_row() {
    let controls = [CONTROL_WIDTH; 8];
    assert_eq!(1, rows_for_layout(1280.0, 1, INPUT_WIDTH, GAP, &controls));
}

#[test]
fn narrow_search_with_replace_wraps_all_controls() {
    let controls = [CONTROL_WIDTH; 8];
    assert_eq!(3, rows_for_layout(420.0, 2, INPUT_WIDTH, GAP, &controls));
}

#[test]
fn search_inputs_wrap_before_controls_when_both_do_not_fit() {
    let controls = [CONTROL_WIDTH; 8];
    assert_eq!(6, rows_for_layout(250.0, 2, INPUT_WIDTH, GAP, &controls));
}
