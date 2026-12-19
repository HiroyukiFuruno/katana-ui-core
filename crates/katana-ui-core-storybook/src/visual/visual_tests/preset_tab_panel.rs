use super::*;

#[test]
fn visual_renderer_draws_nonblank_panel() {
    let canvas = StorybookVisual.render();

    assert_eq!(CANVAS_WIDTH, canvas.width());
    assert_eq!(CANVAS_HEIGHT, canvas.height());
    assert!(canvas.non_background_pixels(palette::DEFAULT_BACKGROUND) > MIN_NON_BACKGROUND_PIXELS);
}

#[test]
fn visual_renderer_covers_required_ui_without_fallback() {
    let report = StorybookVisual.coverage_report();

    assert_eq!(
        crate::requirements::StoryRequirements::required_pages().len(),
        report.required_ui,
    );
    assert!(report.modal_required);
    assert_eq!(0, report.required_ui_fallbacks);
    assert_eq!(0, report.initial_visible_fallbacks);
    assert!(report.selected_preview_visible);
    assert!(report.selected_preview_interaction_visible);
    assert!(report.detail_tables_hidden);
    assert!(report.scrollbar_thumb_bottom);
    assert!(report.contract_rows_fit);
    assert!(report.inspector_rows_fit);
    assert!(report.tree_view_selected);
    assert!(report.tree_view_settings_visible);
    assert!(report.tree_view_line_option_visible);
    assert!(report.tree_view_node_marker_option_visible);
    assert!(report.tree_view_trigger_option_visible);
    assert!(report.tree_view_action_logged);
    assert!(report.panel_scrollbars_visible);
    assert!(report.navigation_collapsed_pixels_changed > OPERATION_DIFF_THRESHOLD);
    assert_eq!(
        LEGACY_DOD_PREVIEW_PAGES.len(),
        report.legacy_preview_signatures,
    );
    assert_eq!(0, report.legacy_preview_signature_collisions);
}

#[test]
fn active_preset_tab_has_measured_bottom_accent() {
    let canvas = StorybookVisual.render_scenario("dark", "button", false);
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let active = layout_metrics::preset_tab_rect(0);
    let inactive = layout_metrics::preset_tab_rect(1);
    let active_bottom_y = active.bottom() - ACTIVE_TAB_SAMPLE_Y_OFFSET;

    assert_eq!(
        Some(palette.accent),
        pixel_at(
            &canvas,
            active.x + ACTIVE_TAB_SAMPLE_X_OFFSET,
            active_bottom_y,
        ),
    );
    assert_ne!(
        Some(palette.accent),
        pixel_at(
            &canvas,
            inactive.x + ACTIVE_TAB_SAMPLE_X_OFFSET,
            active_bottom_y,
        ),
    );
}

#[test]
fn preset_tab_labels_are_measured_inside_each_tab() {
    let facade = UiCoreFacade::default();
    let text = super::super::text::TextRenderer::load(&facade, "body");

    for page in StoryRequirements::required_pages() {
        for label in StoryPresetLabels::for_page(page) {
            let rect = layout_metrics::preset_tab_rect(0);
            let (label_width, clip_width) =
                super::super::preset_tab_label::measured_width_for_test(&text, rect, label);

            assert!(
                label_width <= clip_width,
                "preset tab label must fit: {page}/{label} width={label_width} clip={clip_width}",
            );
        }
    }
}

#[test]
fn every_required_page_preset_tab_labels_fit_clip_width() {
    preset_tab_labels_are_measured_inside_each_tab();
}

#[test]
fn operation_preset_changes_tab_and_canvas_pixels() {
    let before = StorybookVisual.render_scenario("dark", "button", false);
    let after = StorybookVisual.render_scenario("dark", "button", true);
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let active = layout_metrics::preset_tab_rect(layout_metrics::PRESET_INTERACTIVE_INDEX);
    let active_y = active.bottom() - ACTIVE_TAB_SAMPLE_Y_OFFSET;

    assert_eq!(
        Some(palette.accent),
        pixel_at(&after, active.x + ACTIVE_TAB_SAMPLE_X_OFFSET, active_y),
    );
    assert!(selected_detail_pixel_diff(&before, &after) > OPERATION_DETAIL_DIFF_THRESHOLD);
}

#[test]
fn later_preset_tabs_render_as_selected() {
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let edge = StorybookVisual.render_preset("dark", "button", EDGE_PRESET_INDEX, 0);
    let theme = StorybookVisual.render_preset("dark", "button", THEME_PRESET_INDEX, 0);
    let edge_rect = layout_metrics::preset_tab_rect(EDGE_PRESET_INDEX);
    let theme_rect = layout_metrics::preset_tab_rect(THEME_PRESET_INDEX);
    let edge_y = edge_rect.bottom() - ACTIVE_TAB_SAMPLE_Y_OFFSET;
    let theme_y = theme_rect.bottom() - ACTIVE_TAB_SAMPLE_Y_OFFSET;

    assert_eq!(
        Some(palette.accent),
        pixel_at(&edge, edge_rect.x + ACTIVE_TAB_SAMPLE_X_OFFSET, edge_y),
    );
    assert_eq!(
        Some(palette.accent),
        pixel_at(&theme, theme_rect.x + ACTIVE_TAB_SAMPLE_X_OFFSET, theme_y),
    );
}

#[test]
fn panel_scrollbar_visibility_is_rendered_from_state() {
    let visible = StorybookVisual.render_preset_with_scrollbar("dark", "panel", 0, 0, true);
    let hidden = StorybookVisual.render_preset_with_scrollbar("dark", "panel", 0, 0, false);
    let palette = palette::VisualPalette::from_theme(&ThemeSnapshot::dark());
    let thumb = super::super::panel_scrollbars::thumb_rect_for_state(
        super::super::panel_scroll_state::PanelScrollRegion::Preview,
        Default::default(),
        "panel",
        Default::default(),
    );
    let sample_x = thumb.x + thumb.width / 2;
    let sample_y = thumb.y + thumb.height / 2;

    assert_ne!(Some(palette.accent), pixel_at(&visible, sample_x, sample_y));
    assert_ne!(Some(palette.accent), pixel_at(&hidden, sample_x, sample_y));
}

pub(super) fn pixel_at(canvas: &Canvas, x: usize, y: usize) -> Option<u32> {
    canvas.pixels().get(y * canvas.width() + x).copied()
}

pub(super) fn pixel_diff(before: &Canvas, after: &Canvas) -> usize {
    before
        .pixels()
        .iter()
        .zip(after.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}
