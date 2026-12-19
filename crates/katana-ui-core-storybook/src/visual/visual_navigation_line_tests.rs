use super::visual_navigation_support::{
    navigation_expandable_sample_rows, navigation_horizontal_connector_sample_x, navigation_line_x,
    navigation_row_y_and_depth_for_page, navigation_row_y_for_group, navigation_row_y_for_section,
    navigation_sample_rows, navigation_text_connector_sample_x, render_navigation_canvas,
    require_navigation_value,
};

use super::{StorybookVisual, layout_metrics, palette};

use crate::catalog::story_map::StoryGroup;

use crate::visual::navigation_tree::TreeExpansionState;

use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn navigation_expandable_rows_draw_horizontal_elbow() -> Result<(), String> {
    let expansion = TreeExpansionState::default();
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let canvas = render_navigation_canvas(true, false, "tree-view");

    for (depth, row_y) in require_navigation_value(
        navigation_expandable_sample_rows(expansion),
        "navigation expandable sample rows should be visible",
    )? {
        let y = row_y + layout_metrics::NAV_ROW_HEIGHT / 2;

        assert_eq!(
            Some(palette.border),
            super::visual_navigation_support::pixel_at(
                &canvas,
                navigation_horizontal_connector_sample_x(depth),
                y,
            ),
            "expandable navigation row should draw horizontal elbow at depth {depth}",
        );
    }
    Ok(())
}

#[test]
fn navigation_leaf_page_rows_do_not_draw_horizontal_elbow() -> Result<(), String> {
    let expansion = TreeExpansionState::default();
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let canvas = render_navigation_canvas(true, false, "button");

    for page in ["button", "theme-tokens"] {
        let (row_y, depth) = require_navigation_value(
            navigation_row_y_and_depth_for_page(expansion, page),
            "page row should be visible",
        )?;
        let y = row_y + layout_metrics::NAV_ROW_HEIGHT / 2;

        assert_ne!(
            Some(palette.border),
            super::visual_navigation_support::pixel_at(
                &canvas,
                navigation_horizontal_connector_sample_x(depth),
                y,
            ),
            "leaf navigation row must not draw a horizontal elbow for {page}",
        );
    }
    Ok(())
}

#[test]
fn navigation_text_connectors_skip_leaf_page_rows_when_enabled() -> Result<(), String> {
    let expansion = TreeExpansionState::default();
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let canvas = render_navigation_canvas(true, true, "button");

    for page in ["button", "theme-tokens"] {
        let (row_y, depth) = require_navigation_value(
            navigation_row_y_and_depth_for_page(expansion, page),
            "page row should be visible",
        )?;
        let y = row_y + layout_metrics::NAV_ROW_HEIGHT / 2;

        assert_ne!(
            Some(palette.border),
            super::visual_navigation_support::pixel_at(
                &canvas,
                navigation_horizontal_connector_sample_x(depth),
                y,
            ),
            "leaf navigation row must not draw an elbow for {page} even when text connectors are enabled",
        );
        assert_ne!(
            Some(palette.border),
            super::visual_navigation_support::pixel_at(
                &canvas,
                navigation_text_connector_sample_x(depth),
                y,
            ),
            "leaf navigation row must not draw text connector for {page} when enabled",
        );
    }
    Ok(())
}

#[path = "visual_navigation_line_tests/navigation_connectors_text.rs"]
mod navigation_connectors_text;
