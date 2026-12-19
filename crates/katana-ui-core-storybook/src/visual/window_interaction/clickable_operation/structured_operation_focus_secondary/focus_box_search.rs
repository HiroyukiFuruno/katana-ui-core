use super::{
    SearchControlScreenAction, SegmentedToggleScreenAction, SelectionScreenAction,
    SplitPaneStoryAction, StorybookWindowState, ThemeTokensStoryAction, preview_detail,
};

pub(in super::super) fn focus_split_pane(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("split-pane").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_split_pane_action(SplitPaneStoryAction::Focus);
    true
}

pub(in super::super) fn focus_theme_tokens(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("theme-tokens").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_theme_tokens_action(ThemeTokensStoryAction::Focus);
    true
}

pub(in super::super) fn focus_notification_toast(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("notification-toast").contains(x, y) {
        return false;
    }
    state.screen_state.register_notification_toast_focus();
    true
}

pub(in super::super) fn focus_popover(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("popover").contains(x, y) {
        return false;
    }
    state.screen_state.register_popover_focus();
    true
}

pub(in super::super) fn focus_hover_card(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("hover-card").contains(x, y) {
        return false;
    }
    state.screen_state.register_hover_card_focus();
    true
}

pub(in super::super) fn focus_search_box(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("search-box").contains(x, y) {
        return false;
    }
    state.screen_state.register_search_box_action(
        crate::visual::search_box_screen_state::SearchBoxScreenAction::Focus,
    );
    true
}

pub(in super::super) fn focus_search_control(
    state: &mut StorybookWindowState,
    x: usize,
    y: usize,
) -> bool {
    if !preview_detail::component_action_hit_rect("search-control-strip").contains(x, y) {
        return false;
    }
    state
        .screen_state
        .register_search_control_action(SearchControlScreenAction::Focus);
    true
}

#[path = "focus_box_search/component_focus.rs"]
mod component_focus;
pub(in super::super) use component_focus::ComponentFocus;
