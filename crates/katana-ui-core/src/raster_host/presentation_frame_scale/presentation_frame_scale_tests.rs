use super::*;

#[test]
fn exact_integer_presentation_covers_up_down_equal_and_invalid_scales() {
    let source = patterned_canvas(4, 4);
    assert!(try_present_exact_integer_scale(&source, 2, 2).is_some());
    assert!(try_present_exact_integer_scale(&source, 8, 8).is_some());
    assert!(try_present_exact_integer_scale(&source, 4, 4).is_some());
    assert!(try_present_exact_integer_scale(&source, 3, 3).is_none());
    assert_eq!(None, exact_integer_scale(0, 4, 2, 2));
    assert_eq!(None, exact_integer_scale(4, 4, 2, 4));

    let mut target = Canvas::new(1, 1, 0);
    assert!(try_present_exact_integer_scale_into(
        &source,
        &mut target,
        2,
        2
    ));
    assert!(try_present_exact_integer_scale_into(
        &source,
        &mut target,
        8,
        8
    ));
    assert!(!try_present_exact_integer_scale_into(
        &source,
        &mut target,
        3,
        3
    ));
}

#[test]
fn exact_integer_region_presentation_covers_all_guards_and_scale_paths() {
    let source = patterned_canvas(6, 6);
    assert_invalid_region_inputs(&source);

    let source_2x = patterned_canvas(4, 4);
    let mut target_2x = Canvas::new(2, 2, 0);
    assert!(try_present_exact_integer_scale_region_into(
        &source_2x,
        &mut target_2x,
        2,
        2,
        0,
        0
    ));
    assert!(try_present_exact_integer_scale_region_into(
        &source_2x,
        &mut target_2x,
        0,
        0,
        2,
        2
    ));

    let mut target_3x = Canvas::new(2, 2, 0);
    assert!(try_present_exact_integer_scale_region_into(
        &source,
        &mut target_3x,
        0,
        0,
        2,
        2
    ));
}

fn assert_invalid_region_inputs(source: &Canvas) {
    let mut empty = Canvas::new(0, 0, 0);
    assert!(!try_present_exact_integer_scale_region_into(
        source, &mut empty, 0, 0, 1, 1
    ));
    let mut incompatible = Canvas::new(CANVAS_EDGE, CANVAS_EDGE, 0);
    assert!(!try_present_exact_integer_scale_region_into(
        source,
        &mut incompatible,
        0,
        0,
        1,
        1
    ));
    let small = patterned_canvas(2, 2);
    let mut large = Canvas::new(CANVAS_EDGE, CANVAS_EDGE, 0);
    assert!(!try_present_exact_integer_scale_region_into(
        &small, &mut large, 0, 0, 1, 1
    ));
}

fn patterned_canvas(width: usize, height: usize) -> Canvas {
    let mut canvas = Canvas::new(width, height, 0);
    for y in 0..height {
        for x in 0..width {
            canvas.fill_rect(x, y, 1, 1, (y * width + x + 1) as u32);
        }
    }
    canvas
}

const CANVAS_EDGE: usize = 4;
