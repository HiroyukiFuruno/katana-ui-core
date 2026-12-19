use super::*;

#[test]
fn active_preset_tab_is_connected_to_preview_surface() {
    let active = layout_metrics::preset_tab_rect(0);

    assert_eq!(active.bottom(), preview_detail::selected_hero_y());
}

#[test]
fn katana_storybook_typography_and_spacing_samples_fit_preview_lane() {
    assert!(preview::summary_controls_right_edge() < layout_metrics::INSPECTOR_X);
    assert_eq!(24, preview::summary_control_height());
    assert_eq!(0, layout_metrics::PRESET_GAP);
    assert_eq!(24, layout_metrics::NAV_ROW_HEIGHT);
    assert_eq!(28, layout_metrics::NAV_ROW_STEP);
}

#[test]
fn scrolled_storybook_viewport_changes_pixels() {
    let before = StorybookVisual.render_scenario("dark", "button", false);
    let after =
        StorybookVisual.render_scrolled("dark", "button", false, layout_metrics::SCROLL_STEP);

    assert!(pixel_diff(&before, &after) > OPERATION_DIFF_THRESHOLD);
}

#[test]
fn legacy_01_24_pages_have_dedicated_preview_signatures() {
    let mut renderer = render::StorybookFrameRenderer::new();
    let mut signatures = BTreeMap::new();
    for page in LEGACY_DOD_PREVIEW_PAGES {
        let canvas = render_legacy_preview(&mut renderer, page);
        let signature = hero_preview_signature(&canvas);
        let previous = signatures.insert(signature, *page);
        assert!(
            previous.is_none(),
            "preview signature duplicated: {previous:?} and {page}",
        );
    }

    assert_eq!(LEGACY_DOD_PREVIEW_PAGES.len(), signatures.len());
    assert_eq!(2, renderer.stats().theme_caches);
}

pub(super) fn render_legacy_preview(
    renderer: &mut render::StorybookFrameRenderer,
    page: &'static str,
) -> Canvas {
    renderer.render(render::StorybookRenderOptions {
        theme_id: "dark",
        selected_page: page,
        selected_instance_id: crate::visual::window_interaction::DEFAULT_INSTANCE_ID,
        preset_index: 0,
        preset_tab_scroll_x: preset_tab_scroll::active_index_scroll_x(page, 0),
        scroll_y: 0,
        scrollbar_visible: true,
        panel_scroll: panel_scroll_state::PanelScrollOffsets::default(),
        tree_expansion: navigation_tree::TreeExpansionState::default(),
        show_navigation_lines: true,
        show_navigation_text_connectors: false,
        screen_state: screen_state::StorybookScreenState::default(),
    })
}

pub(super) fn hero_preview_signature(canvas: &Canvas) -> u64 {
    let (x, y, width, height) = preview_contract::selected_detail_rect();
    let mut signature = PREVIEW_SIGNATURE_SEED;
    for current_y in y..y + height {
        for current_x in x..x + width {
            let index = current_y * canvas.width() + current_x;
            let pixel = u64::from(canvas.pixels()[index]);
            signature ^= pixel.wrapping_add(index as u64);
            signature = signature.wrapping_mul(PREVIEW_SIGNATURE_PRIME);
        }
    }
    signature
}

pub(super) fn selected_detail_pixel_diff(before: &Canvas, after: &Canvas) -> usize {
    let (x, y, width, height) = preview_contract::selected_detail_rect();
    let mut diff = 0;
    for current_y in y..y + height {
        for current_x in x..x + width {
            let index = current_y * before.width() + current_x;
            if before.pixels()[index] != after.pixels()[index] {
                diff += 1;
            }
        }
    }
    diff
}
