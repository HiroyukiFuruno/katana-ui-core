use super::*;

#[test]
fn theme_tokens_accepts_component_owned_preset_tabs() {
    let mut state = StorybookWindowState {
        selected_page: "theme-tokens",
        ..StorybookWindowState::default()
    };
    let light_palette = layout_metrics::preset_tab_rect(1);

    assert!(apply_click(
        &mut state,
        light_palette.x + 1,
        light_palette.y + 1
    ));
    assert_eq!(1, state.preset_index);
}

#[test]
fn click_mapping_toggles_tree_sections() {
    let mut state = StorybookWindowState::default();
    let target = section_click_target(StoryGroup::Forms, StorySection::Selection);

    assert!(target.is_some());
    assert!(
        state
            .tree_expansion
            .is_section_open(StoryGroup::Forms, StorySection::Selection)
    );
    if let Some((x, y)) = target {
        assert!(apply_click(&mut state, x, y));
    }
    assert!(
        !state
            .tree_expansion
            .is_section_open(StoryGroup::Forms, StorySection::Selection)
    );

    if let Some((x, y)) = target {
        assert!(apply_click(&mut state, x, y));
    }
    assert!(
        state
            .tree_expansion
            .is_section_open(StoryGroup::Forms, StorySection::Selection)
    );
}

#[test]
fn viewport_click_mapping_keeps_navigation_rows_aligned_after_root_scroll() {
    let mut state = StorybookWindowState {
        scroll_y: layout_metrics::SCROLL_STEP,
        panel_scroll: PanelScrollOffsets {
            root_y: layout_metrics::SCROLL_STEP,
            navigation_y: layout_metrics::NAV_ROW_STEP,
            ..PanelScrollOffsets::default()
        },
        ..StorybookWindowState::default()
    };
    let target = visible_navigation_target_in_viewport(&state);

    assert!(target.is_some());
    if let Some((x, logical_y, target_page)) = target {
        let visible_y =
            logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
        let content_y = click_content_y(&state, x, visible_y);

        assert!(apply_click(&mut state, x, content_y));
        assert_eq!(target_page, state.selected_page);
    }
}

#[test]
fn click_mapping_can_select_nested_story_with_navigation_scroll() {
    let mut state = StorybookWindowState {
        selected_page: "button",
        panel_scroll: PanelScrollOffsets {
            root_y: layout_metrics::SCROLL_STEP,
            navigation_y: layout_metrics::NAV_ROW_STEP,
            ..PanelScrollOffsets::default()
        },
        ..StorybookWindowState::default()
    };
    let target = click_target_for_page_in_state("select-box", &state);

    assert!(target.is_some());
    if let Some((x, logical_y)) = target {
        let visible_y =
            logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
        let content_y = click_content_y(&state, x, visible_y);
        assert!(apply_click(&mut state, x, content_y));
        assert_eq!("select-box", state.selected_page);
    }
}

#[test]
fn navigation_scroll_is_retained_when_selecting_visible_row_after_deep_scroll() {
    let mut state = StorybookWindowState::default();
    let deep_scroll = PanelScrollOverflowModel::max_scroll_y_for(
        PanelScrollRegion::Navigation,
        state.selected_page,
        state.tree_expansion,
    );
    state.panel_scroll.navigation_y = deep_scroll;
    let before_scroll = state.panel_scroll.navigation_y;
    let target = visible_navigation_target_in_viewport(&state);

    assert!(before_scroll > 0);
    assert!(target.is_some());
    if let Some((x, logical_y, target_page)) = target {
        let visible_y =
            logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
        let content_y = click_content_y(&state, x, visible_y);

        assert!(apply_click(&mut state, x, content_y));
        assert_eq!(target_page, state.selected_page);
        assert_eq!(
            before_scroll, state.panel_scroll.navigation_y,
            "selecting a deep navigation row must not reset the navigation scroll position"
        );
        let visible_after =
            logical_y.saturating_sub(state.panel_scroll.navigation_y + state.panel_scroll.root_y);
        let panel = layout_metrics::navigation_menu_panel_rect();
        assert!(panel.contains(x, visible_after));
    }
}

pub(super) fn visible_navigation_target_in_viewport(
    state: &StorybookWindowState,
) -> Option<(usize, usize, &'static str)> {
    let panel = layout_metrics::navigation_menu_panel_rect();
    let x = layout_metrics::NAV_ROW_X + 1;
    for visible_y in panel.y..panel.bottom() {
        let logical_y = visible_y + state.panel_scroll.root_y + state.panel_scroll.navigation_y;
        if let Some(
            NavigationRow::Page { page, .. } | NavigationRow::PageWithoutSection { page, .. },
        ) = row_from_click(x, logical_y, state.tree_expansion)
        {
            return Some((x, logical_y, page));
        }
    }
    None
}

pub(super) fn section_click_target(
    group: StoryGroup,
    section: StorySection,
) -> Option<(usize, usize)> {
    for y in 0..render::HEIGHT {
        let x = layout_metrics::NAV_ROW_X + 1;
        if row_from_click(x, y, Default::default())
            == Some(NavigationRow::Section { group, section })
        {
            return Some((x, y));
        }
    }
    None
}
