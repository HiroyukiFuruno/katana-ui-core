const EMPTY_PRESENTATION_SCALE: usize = 3;
use super::{
    present_frame, present_frame_for_window, present_frame_for_window_into,
    present_frame_region_for_window_into,
};
use crate::visual::canvas::Canvas;

const BACKGROUND: u32 = 0x111111;
const BLACK: u32 = 0x000000;
const WHITE: u32 = 0xffffff;
const DARK_MID: u32 = 0x404040;
const LIGHT_MID: u32 = 0xbfbfbf;

#[test]
fn presented_frame_matches_window_size() {
    let source = Canvas::new(4, 2, WHITE);
    let presented = present_frame(&source, 12, 8, BACKGROUND);

    assert_eq!(12, presented.width());
    assert_eq!(8, presented.height());
}

#[test]
fn presented_frame_for_window_matches_window_size_when_hidpi_logical_size_matches() {
    let source = Canvas::new_scaled(1440, 920, 2.0, BACKGROUND);

    let presented = present_frame_for_window(&source, 1440, 920, BACKGROUND);

    assert_eq!(1440, presented.width());
    assert_eq!(920, presented.height());
    assert_eq!(1440, presented.logical_width());
    assert_eq!(920, presented.logical_height());
    assert_eq!(1.0, presented.scale_factor());
}

#[test]
fn presented_frame_for_window_fits_when_logical_size_differs() {
    let source = Canvas::new_scaled(1440, 920, 2.0, BACKGROUND);

    let presented = present_frame_for_window(&source, 1280, 900, BACKGROUND);

    assert_eq!(1280, presented.width());
    assert_eq!(900, presented.height());
    assert_eq!(1280, presented.logical_width());
    assert_eq!(900, presented.logical_height());
}

#[test]
fn presented_frame_uses_interpolation_when_scale_is_fractional() {
    let mut source = Canvas::new(2, 1, BLACK);
    source.set(1, 0, WHITE);

    let presented = present_frame(&source, 5, 2, BACKGROUND);
    let interpolation_x = 1;
    let second_interpolation_x = 2;
    let interpolated_y = 1;
    let dark_index = presented.width() * interpolated_y + interpolation_x;
    let light_index = presented.width() * interpolated_y + second_interpolation_x;

    assert_eq!(DARK_MID, presented.pixels()[dark_index]);
    assert_eq!(LIGHT_MID, presented.pixels()[light_index]);
}

#[test]
fn presented_frame_uses_nearest_neighbor_when_integer_upscale_matches() {
    let mut source = Canvas::new(2, 1, BLACK);
    source.set(1, 0, WHITE);

    let presented = present_frame(&source, 4, 2, BACKGROUND);

    assert_eq!(BLACK, presented.pixels()[0]);
    assert_eq!(BLACK, presented.pixels()[1]);
    assert_eq!(WHITE, presented.pixels()[2]);
    assert_eq!(WHITE, presented.pixels()[3]);
}

#[test]
fn presented_frame_downsamples_integer_scale_with_interpolation() {
    let mut source = Canvas::new(2, 1, BLACK);
    source.set(1, 0, WHITE);

    let presented = present_frame(&source, 1, 1, BACKGROUND);

    assert_eq!(0x808080, presented.pixels()[0]);
}

#[test]
fn presented_frame_downsamples_integer_scale_without_dropping_subpixels() {
    let mut source = Canvas::new(2, 2, BLACK);
    source.set(1, 0, WHITE);
    source.set(0, 1, WHITE);
    source.set(1, 1, WHITE);

    let presented = present_frame(&source, 1, 1, BACKGROUND);

    assert_eq!(0xbfbfbf, presented.pixels()[0]);
}

#[test]
fn presentation_into_and_region_cover_empty_exact_and_fallback_boundaries() {
    let source = Canvas::new(2, 2, WHITE);
    let mut target = Canvas::new(4, 4, BLACK);

    present_frame_for_window_into(&source, &mut target, 0, 4, BACKGROUND);
    assert_eq!((1, 1), (target.width(), target.height()));
    assert_eq!(BACKGROUND, target.pixels()[0]);

    let empty = Canvas::new(0, 0, WHITE);
    present_frame_for_window_into(&empty, &mut target, 3, 2, BACKGROUND);
    assert_eq!((3, 2), (target.width(), target.height()));
    assert!(target.pixels().iter().all(|pixel| *pixel == BACKGROUND));

    present_frame_for_window_into(&source, &mut target, 4, 4, BACKGROUND);
    assert_eq!((4, 4), (target.width(), target.height()));
    assert!(target.pixels().iter().all(|pixel| *pixel == WHITE));

    present_frame_for_window_into(&source, &mut target, 5, 4, BACKGROUND);
    assert_eq!((5, 4), (target.width(), target.height()));
    assert!(target.pixels().contains(&WHITE));

    assert!(present_frame_region_for_window_into(
        &source,
        &mut target,
        0,
        0,
        0,
        1
    ));
    assert!(!present_frame_region_for_window_into(
        &empty,
        &mut target,
        0,
        0,
        1,
        1
    ));
    let mut empty_target = Canvas::new(0, 0, BLACK);
    assert!(!present_frame_region_for_window_into(
        &source,
        &mut empty_target,
        0,
        0,
        1,
        1
    ));

    assert_present_frame_fallbacks(&source, &empty);
}

fn assert_present_frame_fallbacks(source: &Canvas, empty: &Canvas) {
    let downscaled = present_frame(source, 0, 2, BACKGROUND);
    assert_eq!((1, 1), (downscaled.width(), downscaled.height()));
    let same = present_frame(source, 2, 2, BACKGROUND);
    assert_eq!(source.pixels(), same.pixels());
    let from_empty = present_frame(empty, EMPTY_PRESENTATION_SCALE, 2, BACKGROUND);
    assert!(from_empty.pixels().iter().all(|pixel| *pixel == BACKGROUND));
}
