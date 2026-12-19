use katana_ui_core::interaction::virtualization::{
    RowHeightOverride, RowHeightProvider, VirtualizationConfig, VirtualizationPlanner,
};

const TOTAL_ROWS: usize = 100;

const LARGE_TOTAL_ROWS: usize = 10_000;

const ROW_HEIGHT: u32 = 24;

const COMPACT_ROW_HEIGHT: u32 = 20;

const VIEWPORT_HEIGHT: u32 = 48;

const OVERSCAN_ROWS: usize = 1;

const LARGE_OVERSCAN_ROWS: usize = 3;

const FIRST_SCROLLED_ROW_OFFSET: u32 = ROW_HEIGHT;

const LARGE_VIEWPORT_HEIGHT: u32 = 200;

const LARGE_VIEWPORT_OFFSET: u32 = 1_000;

const FOCUSED_INDEX: usize = 5;

const ANCHOR_INDEX: usize = 2;

const BASE_OFFSET: u32 = 100;

#[test]
fn measured_override_merge_and_scroll_correction_are_pure() {
    let before = RowHeightProvider::Estimated {
        estimated_height: 10,
        measured_overrides: vec![RowHeightOverride {
            index: 1,
            height: 10,
        }],
    };
    let after = VirtualizationPlanner::merge_measured_overrides(
        &before,
        &[
            RowHeightOverride {
                index: 0,
                height: 20,
            },
            RowHeightOverride {
                index: 1,
                height: 30,
            },
        ],
    );

    let correction = VirtualizationPlanner::correct_scroll_offset_after_measurement(
        &before,
        &after,
        BASE_OFFSET,
        ANCHOR_INDEX,
    );

    assert_eq!(BASE_OFFSET, correction.before_offset);
    assert_eq!(BASE_OFFSET + 30, correction.after_offset);
}

#[test]
fn ten_thousand_rows_render_only_viewport_plus_overscan() {
    let config = VirtualizationConfig {
        enabled: true,
        total_count: LARGE_TOTAL_ROWS,
        viewport_offset: LARGE_VIEWPORT_OFFSET,
        viewport_height: LARGE_VIEWPORT_HEIGHT,
        overscan: LARGE_OVERSCAN_ROWS,
        row_height_provider: RowHeightProvider::Fixed {
            height: COMPACT_ROW_HEIGHT,
        },
        keep_focused_in_window: false,
        focused_index: None,
    };
    let viewport_rows = (LARGE_VIEWPORT_HEIGHT / COMPACT_ROW_HEIGHT) as usize;

    let range = VirtualizationPlanner::compute_visible_range(&config);

    assert_eq!(LARGE_TOTAL_ROWS, range.aria_set_size);
    assert!(range.rows.len() <= viewport_rows + (LARGE_OVERSCAN_ROWS * 2));
}

#[test]
fn disabled_config_returns_full_range_for_backward_compatibility() {
    let config = VirtualizationConfig {
        enabled: false,
        total_count: TOTAL_ROWS,
        viewport_offset: LARGE_VIEWPORT_OFFSET,
        viewport_height: VIEWPORT_HEIGHT,
        overscan: LARGE_OVERSCAN_ROWS,
        row_height_provider: RowHeightProvider::Fixed { height: ROW_HEIGHT },
        keep_focused_in_window: true,
        focused_index: Some(FOCUSED_INDEX),
    };

    let range = VirtualizationPlanner::compute_visible_range(&config);

    assert_eq!(0, range.start);
    assert_eq!(TOTAL_ROWS, range.end);
    assert_eq!(TOTAL_ROWS, range.rows.len());
    assert_eq!(None, range.focused_row);
}

#[path = "virtualization_contract/provider_row_range.rs"]
mod provider_row_range;
