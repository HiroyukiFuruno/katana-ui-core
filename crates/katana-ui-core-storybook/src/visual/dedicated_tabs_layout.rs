use super::dedicated_tabs_metrics::{
    GROUP_HEADER_WIDTH, STRIP_LEADING_INSET, STRIP_X, TAB_CLOSE_AREA, TAB_GAP, TAB_HEIGHT, TAB_Y,
    tab_width,
};

use super::dedicated_tabs_scroll;

use super::layout_metrics::LayoutRect;

use super::screen_state_tabs::{TabsScreenGroup, TabsScreenState, TabsScreenTab};

pub(super) enum TabsLayoutItem<'a> {
    GroupHeader {
        group: &'a TabsScreenGroup,
        title: &'a str,
        color: u32,
        rect: LayoutRect,
    },
    Tab {
        tab: &'a TabsScreenTab,
        rect: LayoutRect,
    },
}

fn push_grouped_tabs<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    state: &'a TabsScreenState,
    cursor_x: &mut isize,
    origin_x: usize,
    origin_y: usize,
) {
    for group in &state.groups {
        if !has_visible_group_tabs(state, group.id.as_str()) {
            continue;
        }
        push_group_header(items, group, cursor_x, origin_x, origin_y);
        *cursor_x += (GROUP_HEADER_WIDTH + TAB_GAP) as isize;
        if group.collapsed {
            continue;
        }
        for tab in state
            .tabs
            .iter()
            .filter(|tab| !tab.pinned && tab.group_id.as_deref() == Some(group.id.as_str()))
        {
            push_tab(items, tab, cursor_x, origin_x, origin_y);
        }
    }
}

fn push_ungrouped_tabs<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    state: &'a TabsScreenState,
    cursor_x: &mut isize,
    origin_x: usize,
    origin_y: usize,
) {
    for tab in state
        .tabs
        .iter()
        .filter(|tab| !tab.pinned && tab.group_id.is_none())
    {
        push_tab(items, tab, cursor_x, origin_x, origin_y);
    }
}

fn push_unknown_group_tabs<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    state: &'a TabsScreenState,
    cursor_x: &mut isize,
    origin_x: usize,
    origin_y: usize,
) {
    for tab in state.tabs.iter().filter(|tab| {
        !tab.pinned
            && tab.group_id.as_ref().is_some_and(|group_id| {
                state
                    .groups
                    .iter()
                    .all(|group| group.id.as_str() != group_id.as_str())
            })
    }) {
        push_tab(items, tab, cursor_x, origin_x, origin_y);
    }
}

fn push_tab<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    tab: &'a TabsScreenTab,
    cursor_x: &mut isize,
    origin_x: usize,
    origin_y: usize,
) {
    let width = tab_width(tab);
    if let Some(rect) = clipped_rect(*cursor_x, origin_x, origin_y, width) {
        items.push(TabsLayoutItem::Tab { tab, rect });
    }
    *cursor_x += (width + TAB_GAP) as isize;
}

fn push_group_header<'a>(
    items: &mut Vec<TabsLayoutItem<'a>>,
    group: &'a TabsScreenGroup,
    cursor_x: &isize,
    origin_x: usize,
    origin_y: usize,
) {
    if let Some(rect) = clipped_rect(*cursor_x, origin_x, origin_y, GROUP_HEADER_WIDTH) {
        items.push(TabsLayoutItem::GroupHeader {
            group,
            title: group.title.as_str(),
            color: group.color,
            rect,
        });
    }
}

fn clipped_rect(x: isize, origin_x: usize, origin_y: usize, width: usize) -> Option<LayoutRect> {
    let clip_left = (origin_x + STRIP_X) as isize;
    let clip_right = (origin_x + STRIP_X + super::dedicated_tabs_metrics::STRIP_WIDTH) as isize;
    let left = x.max(clip_left);
    let right = (x + width as isize).min(clip_right);
    if right <= left {
        return None;
    }
    Some(LayoutRect::new(
        left as usize,
        origin_y + TAB_Y,
        (right - left) as usize,
        TAB_HEIGHT,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_rect_lookup_rejects_unknown_and_unpinned_targets() {
        let state = TabsScreenState::default();

        assert_eq!(None, tab_rect_for_id(0, 0, &state, "missing"));
        assert_eq!(None, group_rect_for_id(0, 0, &state, "missing"));
        assert_eq!(None, pin_icon_rect_for_id(0, 0, &state, "missing"));
        assert_eq!(None, pin_icon_rect_for_id(0, 0, &state, "main.rs"));
        assert!(pin_icon_rect_for_id(0, 0, &state, "readme.md").is_some());
    }
}

#[path = "dedicated_tabs_layout/rect_at_hit.rs"]
mod rect_at_hit;
use rect_at_hit::has_visible_group_tabs;
pub(super) use rect_at_hit::{group_hit_at, layout_items, pin_icon_hit_at, tab_hit_at};
#[cfg(test)]
pub(super) use rect_at_hit::{group_rect_for_id, pin_icon_rect_for_id, tab_rect_for_id};
