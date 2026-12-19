use super::{
    CoverageMarkers, DEFAULT_STORYBOOK_PAGE, LEGACY_DETAIL_TABLE_SAMPLE_OFFSET,
    LEGACY_DETAIL_TABLE_Y, PANEL_CHILD_BAR_THICKNESS, PANEL_CHILD_HORIZONTAL_TRACK_WIDTH_INSET,
    PANEL_CHILD_HORIZONTAL_TRACK_X_OFFSET, PANEL_CHILD_TRACK_EDGE_OFFSET,
    PANEL_CHILD_VERTICAL_TRACK_HEIGHT_INSET, PANEL_CHILD_VERTICAL_TRACK_Y_OFFSET,
    PANEL_PREVIEW_SLOT_HEIGHT, PANEL_PREVIEW_SLOT_WIDTH, PANEL_PREVIEW_SLOT_X,
    PANEL_PREVIEW_SLOT_Y, StoryExample, inspector_rows, layout_metrics,
    legacy_preview_signature_stats, navigation_collapsed_pixels_changed, palette,
    panel_scroll_state, panel_scrollbars, preview_contract_rows, preview_detail, render, scrollbar,
    tree_view_option_visible,
};

pub(in super::super) fn build(examples: &[StoryExample]) -> CoverageMarkers {
    let tree_view = examples.iter().find(|it| it.page == "tree-view");
    let legacy_preview = legacy_preview_signature_stats();
    CoverageMarkers {
        selected_preview_visible: selected_preview_visible(),
        selected_preview_interaction_visible: selected_preview_interaction_visible(),
        detail_tables_hidden: detail_tables_hidden(),
        scrollbar_thumb_bottom: scrollbar_thumb_bottom(),
        contract_rows_fit: preview_contract_rows::rows_fit(examples),
        inspector_rows_fit: inspector_rows::rows_fit(examples),
        tree_view_selected: tree_view.is_some(),
        tree_view_settings_visible: tree_view_option_visible(tree_view, "context menu: enabled"),
        tree_view_line_option_visible: tree_view_option_visible(
            tree_view,
            "line: solid 1px enabled",
        ),
        tree_view_node_marker_option_visible: tree_view_option_visible(
            tree_view,
            "node markers: branch/leaf visible",
        ),
        tree_view_trigger_option_visible: tree_view_option_visible(
            tree_view,
            "trigger: icon+text chevron",
        ),
        tree_view_action_logged: tree_view.is_some_and(|it| !it.callback_logs.is_empty()),
        panel_scrollbars_visible: panel_scrollbars_visible(),
        navigation_collapsed_pixels_changed: navigation_collapsed_pixels_changed(),
        legacy_preview_signatures: legacy_preview.signatures,
        legacy_preview_signature_collisions: legacy_preview.collisions,
    }
}

pub(super) fn panel_scrollbars_visible() -> bool {
    let canvas = render::render_storybook_canvas_for("dark", "panel", false);
    let accent =
        palette::VisualPalette::from_theme(&katana_ui_core::theme::ThemeSnapshot::dark()).accent;
    panel_scrollbar_center_is_accent(
        &canvas,
        accent,
        panel_scroll_state::PanelScrollRegion::Navigation,
    ) && panel_scrollbar_center_is_accent(
        &canvas,
        accent,
        panel_scroll_state::PanelScrollRegion::Inspector,
    ) && internal_panel_preview_scrollbar_visible(&canvas, accent, false)
        && internal_panel_preview_scrollbar_visible(&canvas, accent, true)
}

pub(super) fn panel_scrollbar_center_is_accent(
    canvas: &super::super::Canvas,
    accent: u32,
    region: panel_scroll_state::PanelScrollRegion,
) -> bool {
    let thumb = panel_scrollbars::thumb_rect_for_state(
        region,
        panel_scroll_state::PanelScrollOffsets::default(),
        "panel",
        Default::default(),
    );
    pixel_at(
        canvas,
        thumb.x + thumb.width / 2,
        thumb.y + thumb.height / 2,
    ) == Some(accent)
}

pub(super) fn internal_panel_preview_scrollbar_visible(
    canvas: &super::super::Canvas,
    accent: u32,
    horizontal: bool,
) -> bool {
    let component = preview_detail::component_action_hit_rect("panel");
    let rect = if horizontal {
        layout_metrics::LayoutRect::new(
            component.x + PANEL_PREVIEW_SLOT_X + PANEL_CHILD_HORIZONTAL_TRACK_X_OFFSET,
            component.y + PANEL_PREVIEW_SLOT_Y + PANEL_PREVIEW_SLOT_HEIGHT
                - PANEL_CHILD_TRACK_EDGE_OFFSET,
            PANEL_PREVIEW_SLOT_WIDTH - PANEL_CHILD_HORIZONTAL_TRACK_WIDTH_INSET,
            PANEL_CHILD_BAR_THICKNESS,
        )
    } else {
        layout_metrics::LayoutRect::new(
            component.x + PANEL_PREVIEW_SLOT_X + PANEL_PREVIEW_SLOT_WIDTH
                - PANEL_CHILD_TRACK_EDGE_OFFSET,
            component.y + PANEL_PREVIEW_SLOT_Y + PANEL_CHILD_VERTICAL_TRACK_Y_OFFSET,
            PANEL_CHILD_BAR_THICKNESS,
            PANEL_PREVIEW_SLOT_HEIGHT - PANEL_CHILD_VERTICAL_TRACK_HEIGHT_INSET,
        )
    };
    color_count(canvas, rect, accent) > 0
}

pub(super) fn color_count(
    canvas: &super::super::Canvas,
    rect: layout_metrics::LayoutRect,
    color: u32,
) -> usize {
    let mut count = 0;
    for current_y in rect.y..rect.bottom() {
        for current_x in rect.x..rect.right() {
            if pixel_at(canvas, current_x, current_y) == Some(color) {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn pixel_at(canvas: &super::super::Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}

pub(super) fn selected_preview_visible() -> bool {
    visible_in_initial_viewport(preview_detail::selected_hero_y())
}

pub(super) fn selected_preview_interaction_visible() -> bool {
    visible_in_initial_viewport(
        preview_detail::component_action_hit_rect(DEFAULT_STORYBOOK_PAGE).bottom(),
    )
}

pub(super) fn visible_in_initial_viewport(content_y: usize) -> bool {
    content_y < render::VIEWPORT_HEIGHT
}

pub(super) fn detail_tables_hidden() -> bool {
    let canvas = render::render_storybook_canvas_for("dark", DEFAULT_STORYBOOK_PAGE, false);
    let palette = palette::VisualPalette::from_theme(&katana_ui_core::theme::ThemeSnapshot::dark());
    let sample = pixel_at(
        &canvas,
        layout_metrics::PREVIEW_X + LEGACY_DETAIL_TABLE_SAMPLE_OFFSET,
        LEGACY_DETAIL_TABLE_Y + LEGACY_DETAIL_TABLE_SAMPLE_OFFSET,
    );
    sample != Some(palette.code_background) && sample != Some(palette.accent)
}

pub(super) fn scrollbar_thumb_bottom() -> bool {
    let track = scrollbar::track_rect();
    let thumb = scrollbar::thumb_rect(super::super::layout_metrics::MAX_SCROLL_Y);
    thumb.bottom() == track.bottom()
}

pub(super) fn pixel_difference(left: &[u32], right: &[u32]) -> usize {
    left.iter()
        .zip(right.iter())
        .filter(|(left, right)| left != right)
        .count()
}
