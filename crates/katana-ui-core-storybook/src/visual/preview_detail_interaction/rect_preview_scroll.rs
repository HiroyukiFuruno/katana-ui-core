use super::{
    ACTION_MARKER_HEIGHT, BINARY_CHOICE_ACTION_HEIGHT, BUTTON_WIDTH, Canvas, GENERIC_ACTION_HEIGHT,
    GENERIC_ACTION_WIDTH, HERO_HEIGHT, HERO_PREVIEW_X, HERO_PREVIEW_Y, HERO_WIDTH, HERO_Y,
    ICON_TEXT_BUTTON_HEIGHT, ICON_TEXT_BUTTON_REL_X, ICON_TEXT_BUTTON_REL_Y,
    ICON_TEXT_BUTTON_WIDTH, LayoutRect, PANEL_ACTION_HEIGHT, PANEL_ACTION_WIDTH, PREVIEW_X,
    PanelScrollRegion, RenderContext, SVG_BUTTON_HEIGHT, SVG_BUTTON_REL_X, SVG_BUTTON_REL_Y,
    SVG_BUTTON_WIDTH, ScenarioContext, TABS_ACTION_WIDTH, TEXT_BUTTON_HEIGHT, TEXT_BUTTON_REL_X,
    TEXT_BUTTON_REL_Y, TEXT_BUTTON_WIDTH, dedicated_dod_atom_buttons,
    dedicated_dod_layout_scroll_area, is_button_page, panel_scroll_state,
};

pub(in super::super) fn preview_scroll_y(scenario: ScenarioContext<'_>) -> usize {
    let max_scroll = panel_scroll_state::PanelScrollOverflowModel::max_scroll_y_for(
        PanelScrollRegion::Preview,
        scenario.selected_page,
        scenario.tree_expansion,
    );
    if max_scroll > 0 {
        scenario
            .panel_scroll
            .offset_with_max(PanelScrollRegion::Preview, max_scroll)
    } else {
        0
    }
}

pub(in super::super) const fn preview_scroll_x(_scenario: ScenarioContext<'_>) -> usize {
    0
}

pub(in super::super) fn draw_runtime_state(
    canvas: &mut Canvas,
    render: RenderContext<'_>,
    scenario: ScenarioContext<'_>,
) {
    if is_button_page(scenario.selected_page) {
        return;
    }
    if scenario.selected_page == "panel" {
        return;
    }
    if has_inline_state_surface(scenario.selected_page) {
        return;
    }

    let rect = component_action_hit_rect(scenario.selected_page);
    debug_assert!(rect.width > 0);

    if scenario.screen_state.has_settings_override() {
        canvas.stroke_rect(
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            render.palette.accent,
        );
    }

    if !scenario.screen_state.has_widget_action() {
        return;
    }

    canvas.fill_rect(
        rect.x,
        rect.bottom() - ACTION_MARKER_HEIGHT,
        rect.width,
        ACTION_MARKER_HEIGHT,
        render.palette.accent,
    );
}

pub(super) fn has_inline_state_surface(page: &str) -> bool {
    matches!(page, "checkbox" | "radio" | "toggle")
}

pub(in super::super) fn button_action_hit_rect(page: &str) -> LayoutRect {
    match page {
        "svg-button" => LayoutRect::new(
            HERO_PREVIEW_X + SVG_BUTTON_REL_X,
            HERO_PREVIEW_Y + SVG_BUTTON_REL_Y,
            SVG_BUTTON_WIDTH,
            SVG_BUTTON_HEIGHT,
        ),
        "icon-text-button" => LayoutRect::new(
            HERO_PREVIEW_X + ICON_TEXT_BUTTON_REL_X,
            HERO_PREVIEW_Y + ICON_TEXT_BUTTON_REL_Y,
            ICON_TEXT_BUTTON_WIDTH,
            ICON_TEXT_BUTTON_HEIGHT,
        ),
        "text-button" => LayoutRect::new(
            HERO_PREVIEW_X + TEXT_BUTTON_REL_X,
            HERO_PREVIEW_Y + TEXT_BUTTON_REL_Y,
            TEXT_BUTTON_WIDTH,
            TEXT_BUTTON_HEIGHT,
        ),
        "button" => LayoutRect::new(
            HERO_PREVIEW_X + TEXT_BUTTON_REL_X,
            HERO_PREVIEW_Y + TEXT_BUTTON_REL_Y,
            BUTTON_WIDTH,
            TEXT_BUTTON_HEIGHT,
        ),
        _ => LayoutRect::new(0, 0, 0, 0),
    }
}

pub(in super::super) fn component_action_hit_rect(page: &str) -> LayoutRect {
    let button = button_action_hit_rect(page);
    if button.width > 0 {
        return button;
    }
    if page == "panel" {
        return LayoutRect::new(
            HERO_PREVIEW_X,
            HERO_PREVIEW_Y,
            PANEL_ACTION_WIDTH,
            PANEL_ACTION_HEIGHT,
        );
    }
    if page == "toggle" {
        return dedicated_dod_atom_buttons::toggle_row_rect(HERO_PREVIEW_X, HERO_PREVIEW_Y);
    }
    if matches!(page, "checkbox" | "radio") {
        return LayoutRect::new(
            HERO_PREVIEW_X,
            HERO_PREVIEW_Y,
            GENERIC_ACTION_WIDTH,
            BINARY_CHOICE_ACTION_HEIGHT,
        );
    }
    if matches!(page, "tabs" | "closeable-tab-strip") {
        return LayoutRect::new(
            HERO_PREVIEW_X,
            HERO_PREVIEW_Y,
            TABS_ACTION_WIDTH,
            GENERIC_ACTION_HEIGHT,
        );
    }
    if matches!(page, "breadcrumb" | "toast-stack-manager") {
        return LayoutRect::new(
            HERO_PREVIEW_X,
            HERO_PREVIEW_Y,
            TABS_ACTION_WIDTH,
            GENERIC_ACTION_HEIGHT,
        );
    }
    if page == "scroll-area" {
        return dedicated_dod_layout_scroll_area::frame_rect(HERO_PREVIEW_X, HERO_PREVIEW_Y);
    }
    LayoutRect::new(
        HERO_PREVIEW_X,
        HERO_PREVIEW_Y,
        GENERIC_ACTION_WIDTH,
        GENERIC_ACTION_HEIGHT,
    )
}

pub(in super::super) const fn selected_hero_y() -> usize {
    HERO_Y
}

pub(in super::super) const fn selected_hero_rect() -> (usize, usize, usize, usize) {
    (PREVIEW_X, HERO_Y, HERO_WIDTH, HERO_HEIGHT)
}
